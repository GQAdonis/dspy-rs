use crate::error::Result;
use crate::evaluations::{Dataset, Metric};
use crate::modules::{Module, Predict};
use crate::optimizers::Teleprompter;
use crate::primitives::{Example, Record};
use crate::propose::{
    dataset_summary::DatasetSummaryGenerator, grounded_propose::GroundedProposeGenerator,
};
use async_trait::async_trait;
use futures::stream::{self, StreamExt};
use std::sync::Arc;

/// MIPRO: Multi-prompt Instruction Proposal Optimizer.
/// Uses dataset summaries to propose grounded instructions.
pub struct MIPRO {
    pub metric: Metric,
    pub breadth: usize,
    pub depth: usize,
    pub instruction_model: Arc<dyn crate::models::LanguageModel>,
    pub summary_model: Arc<dyn crate::models::LanguageModel>,
    pub view_data_batch_size: usize,
}

impl MIPRO {
    pub fn new(metric: Metric, instruction_model: Arc<dyn crate::models::LanguageModel>) -> Self {
        Self {
            metric,
            breadth: 5,
            depth: 2,
            summary_model: instruction_model.clone(),
            instruction_model,
            view_data_batch_size: 5,
        }
    }
}

#[async_trait]
impl Teleprompter<Predict> for MIPRO {
    async fn compile(&self, student: Predict, trainset: &Dataset) -> Result<Predict> {
        println!("Starting MIPRO optimization...");

        // 1. Summarize Dataset
        println!("Generating dataset summary...");
        let summarizer = DatasetSummaryGenerator::new(self.summary_model.clone());

        let mut summary_input = Record::new();
        let subset: Vec<String> = trainset
            .examples
            .iter()
            .take(self.view_data_batch_size)
            .map(|e| e.to_string())
            .collect();
        summary_input.insert("examples", subset.join("\n---\n"));

        let summary_pred = summarizer.forward(&Example::new(summary_input)).await?;
        let summary = summary_pred
            .record
            .get("summary")
            .and_then(|v| v.as_str())
            .unwrap_or("No summary generated.")
            .to_string();

        println!("Dataset Summary: {}", summary);

        let proposer = Arc::new(GroundedProposeGenerator::new(
            self.instruction_model.clone(),
        ));
        let mut candidates = Vec::new();

        let mut meta_record = Record::new();
        meta_record.insert("dataset_summary", summary.clone());
        meta_record.insert("examples", subset.join("\n---\n"));
        meta_record.insert("tip", "Focus on generalizability.");

        let meta_example = Example::new(meta_record);

        // Generate 'breadth' candidates
        println!("Generating {} candidates...", self.breadth);

        let tasks = (0..self.breadth).map(|_| {
            let p = proposer.clone();
            let ex = meta_example.clone();
            async move { p.forward(&ex).await }
        });
        let results = stream::iter(tasks)
            .buffer_unordered(5)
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

        candidates.sort();
        candidates.dedup();
        println!("Generated {} unique candidates.", candidates.len());

        // 3. Evaluate and Select
        let mut best_score = -1.0;
        let mut best_student = student.clone();

        // Baseline eval
        // best_score = evaluate(&student)... // optional

        for cand in candidates {
            let mut candidate_student = student.clone();
            candidate_student.signature.instruction = cand.clone();

            // Evaluate
            // Reuse logic from COPRO or shared utility.
            // For now, inline simplified sequential eval or use Evaluate.
            // Reuse simple eval.
            let score = evaluate_student(&candidate_student, trainset, self.metric).await?;
            println!("Candidate: '{}' -> Score: {:.4}", cand, score);

            if score > best_score {
                best_score = score;
                best_student = candidate_student;
            }
        }

        println!("MIPRO Best Score: {:.4}", best_score);
        Ok(best_student)
    }
}

async fn evaluate_student(student: &Predict, dataset: &Dataset, metric: Metric) -> Result<f64> {
    crate::evaluations::Evaluate::new(metric, 4)
        .run(student, dataset)
        .await
}
