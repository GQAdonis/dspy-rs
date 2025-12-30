use crate::error::Result;
use crate::pmpo::phases::p6_evaluation::EvaluationOutput;
use crate::pmpo::sper::SperLoop;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresentationOutput {
    pub final_text: String,
    pub format: String, // markdown, json, etc.
}

#[derive(Debug, Clone, Copy)]
pub struct Phase7Presentation;

#[async_trait]
impl SperLoop<EvaluationOutput, PresentationOutput> for Phase7Presentation {
    async fn execute(&self, input: &EvaluationOutput, _plan: &str) -> Result<PresentationOutput> {
        Ok(PresentationOutput {
            final_text: input.verified_response.clone(),
            format: "markdown".to_string(),
        })
    }
}
