use crate::evaluations::{Dataset, Metric};
use crate::modules::{Module, Predict};

use crate::primitives::Example;
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::sync::Arc;

pub struct BootstrapRandomSearch<M: Module> {
    pub teacher: Arc<M>,
    pub metric: Metric,
    pub valset: Option<Dataset>,
    pub num_candidate_programs: usize,
    pub num_threads: usize,
}

impl<M: Module> BootstrapRandomSearch<M> {
    pub fn new(
        teacher: Arc<M>,
        metric: Metric,
        valset: Option<Dataset>,
        num_candidate_programs: usize,
    ) -> Self {
        Self {
            teacher,
            metric,
            valset,
            num_candidate_programs,
            num_threads: 1,
        }
    }

    pub async fn compile(&self, student: Predict, dataset: &Dataset) -> Predict {
        // 1. Validate info
        println!("BootstrapRandomSearch: Compiling...");

        // 2. Bootstrap traces using standard BootstrapFewShot logic
        // We reuse BootstrapFewShot to generate the "pool" of potential demos.
        // We replicate logic here to capture pool directly.

        // A. Generate "Teacher" traces -> Pool
        let mut pool = Vec::new();
        for example in &dataset.examples {
            // Teacher prediction
            if let Ok(prediction) = self.teacher.forward(example).await {
                let score = (self.metric)(example, &prediction);
                if score >= 1.0 {
                    let mut demo_record = example.record.clone();
                    for (k, v) in &prediction.record.fields {
                        demo_record.insert(k, v.clone());
                    }
                    pool.push(Example::new(demo_record));
                }
            }
        }
        println!("Generated pool of {} demos.", pool.len());

        if pool.is_empty() {
            return student;
        }

        // B. Search (Random Candidates)
        // If validation set is present, use it. Else use train set (bad practice but fallback).
        let eval_set = self.valset.as_ref().unwrap_or(dataset);

        let mut best_score = -1.0;
        let mut best_program = student.clone();

        let mut rng = thread_rng();

        for i in 0..self.num_candidate_programs {
            let mut candidate = student.clone();
            // Randomly sample k demos from pool (e.g. k=5? or student's setting?)
            // Default k=5
            let k = 5;
            let mut sampled_demos = pool.clone();
            sampled_demos.shuffle(&mut rng);
            let demos: Vec<Example> = sampled_demos.into_iter().take(k).collect();

            candidate.demos = demos.clone();

            // Evaluate
            let mut total_score = 0.0;
            let mut count = 0;
            for ex in &eval_set.examples {
                if let Ok(pred) = candidate.forward(ex).await {
                    total_score += (self.metric)(ex, &pred);
                    count += 1;
                }
            }
            let avg_score = if count > 0 {
                total_score / count as f64
            } else {
                0.0
            };

            println!("Candidate {} score: {:.4}", i, avg_score);

            if avg_score > best_score {
                best_score = avg_score;
                best_program = candidate;
            }
        }

        println!("Best score: {:.4}", best_score);
        best_program
    }
}
