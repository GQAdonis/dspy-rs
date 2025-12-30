use crate::error::Result;
use crate::pmpo::phases::p5_operation::OperationOutput;
use crate::pmpo::sper::SperLoop;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationOutput {
    pub score: f32,
    pub critique: String,
    pub verified_response: String,
}

#[derive(Debug, Clone, Copy)]
pub struct Phase6Evaluation;

#[async_trait]
impl SperLoop<OperationOutput, EvaluationOutput> for Phase6Evaluation {
    async fn execute(&self, input: &OperationOutput, _plan: &str) -> Result<EvaluationOutput> {
        Ok(EvaluationOutput {
            score: 1.0,
            critique: "No critique".to_string(),
            verified_response: input.results.first().cloned().unwrap_or_default(),
        })
    }
}
