use crate::error::Result;
use crate::evaluations::{Dataset, Metric};
use crate::modules::{Module, Predict};
use crate::optimizers::Teleprompter;
use crate::primitives::Example;
use crate::propose::instruction_proposal::InstructionProposalGenerator;
use async_trait::async_trait;
use futures::stream::{self, StreamExt};
use std::sync::Arc;

/// COPRO: Coordinate Ascent Program Optimizer.
/// Optimizes instructions by proposing and evaluating candidates.
pub struct COPRO {
    pub metric: Metric,
    pub breadth: usize,
    pub depth: usize,
    pub instruction_model: Arc<dyn crate::models::LanguageModel>,
    pub track_history: bool,
}

impl COPRO {
    pub fn new(metric: Metric, instruction_model: Arc<dyn crate::models::LanguageModel>) -> Self {
        Self {
            metric,
            breadth: 5,
            depth: 3,
            instruction_model,
            track_history: true,
        }
    }

    pub fn with_breadth(mut self, breadth: usize) -> Self {
        self.breadth = breadth;
        self
    }

    pub fn with_depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }
}

#[async_trait]
impl Teleprompter<Predict> for COPRO {
    async fn compile(&self, student: Predict, trainset: &Dataset) -> Result<Predict> {
        println!(
            "Starting COPRO optimization (depth={}, breadth={})",
            self.depth, self.breadth
        );

        let mut best_student = student.clone();
        let mut best_score = evaluate_student(&best_student, trainset, self.metric).await?;
        println!("Initial Score: {:.4}", best_score);

        // History of attempts: (Instruction, Score)
        let mut history: Vec<(String, f64)> = Vec::new();

        // Initialize
        let _proposer = InstructionProposalGenerator::new(self.instruction_model.clone()); // Unused? Or used for breadth?
        // Ah, I see I re-instantiate it later in line 99.
        // I should remove this line if it's unused.

        for d in 0..self.depth {
            println!("Round {}/{}", d + 1, self.depth);

            // 1. Generate Candidates
            // We construct an example for the proposer
            // Input: basic_instruction (current), examples (few-shot from trainset), attempt_history
            // For now, simpler construction
            let current_instruction = best_student.signature.instruction.clone();

            // Create input example for proposer
            let mut meta_record = crate::primitives::Record::new();
            meta_record.insert("basic_instruction", current_instruction.clone());
            // Add a few examples from trainset as context
            let samples: Vec<String> = trainset
                .examples
                .iter()
                .take(3)
                .map(|e| e.to_string())
                .collect();
            meta_record.insert("examples", samples.join("\n---\n"));

            // History string
            let history_str = history
                .iter()
                .map(|(inst, score)| format!("Instruction: {}\nScore: {:.4}", inst, score))
                .collect::<Vec<_>>()
                .join("\n\n");
            meta_record.insert("attempt_history", history_str);

            let meta_example = Example::new(meta_record);

            // Propose candidates
            // We want `breadth` candidates.
            // Currently `InstructionProposalGenerator` returns 1 prediction.
            // We should ideally run it multiple times with high temperature or n > 1.
            // For now, we run it `breadth` times sequentially or parallel.
            let mut candidates = Vec::new();

            // Parallel generation
            // Note: Proposer needs to use high temperature to get diversity if n=1.
            let proposer = Arc::new(InstructionProposalGenerator::new(
                self.instruction_model.clone(),
            ));

            let tasks = (0..self.breadth).map(|_| {
                let p = proposer.clone();
                let ex = meta_example.clone();
                async move { p.forward(&ex).await }
            });
            let results = stream::iter(tasks)
                .buffer_unordered(5) // max concurrency
                .collect::<Vec<_>>()
                .await;

            for res in results {
                if let Ok(pred) = res {
                    if let Some(prop) = pred.record.get("proposed_instruction") {
                        if let Some(s) = prop.as_str() {
                            candidates.push(s.to_string());
                        }
                    }
                }
            }

            // Deduplicate
            candidates.sort();
            candidates.dedup();
            println!("Generated {} unique candidates", candidates.len());

            // 2. Evaluate Candidates
            let mut round_best_score = -1.0;
            let mut round_best_instruction = String::new();

            for cand in candidates {
                let mut candidate_student = best_student.clone();
                // Update instruction
                candidate_student.signature.instruction = cand.clone();

                // Eval
                let score = evaluate_student(&candidate_student, trainset, self.metric).await?;

                // Track
                history.push((cand.clone(), score));

                if score > round_best_score {
                    round_best_score = score;
                    round_best_instruction = cand;
                }
            }

            println!("Round Best: {:.4}", round_best_score);

            // 3. Selection
            if round_best_score > best_score {
                best_score = round_best_score;
                best_student.signature.instruction = round_best_instruction;
                println!("New Best Found!");
            } else {
                println!("No improvement this round.");
            }
        }

        Ok(best_student)
    }
}

/// Helper to evaluate a student
async fn evaluate_student(student: &Predict, dataset: &Dataset, metric: Metric) -> Result<f64> {
    // We can use `Evaluate` struct from `evaluations` if we want convenient progress/parallelism
    // But `Evaluate` currently prints things.
    // Let's implement simple parallel eval here or reuse `Evaluate` if we can make it quiet.
    // `Evaluate` struct is public.
    use crate::evaluations::Evaluate;
    let _eval = Evaluate::new(metric, 8); // logical cores
    // eval.display_progress = false; // field is public
    // We need to modify `Evaluate` to allow silencing?
    // It has `pub display_progress: bool`.
    // Let's instantiate and set it.
    let mut evaluator = Evaluate::new(metric, 4);
    evaluator.display_progress = false;
    evaluator.run(student, dataset).await
}
