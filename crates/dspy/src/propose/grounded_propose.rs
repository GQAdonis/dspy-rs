use crate::error::Result;
use crate::modules::{Module, Predict};
use crate::primitives::{Example, Prediction};
use crate::signatures::Signature;
use async_trait::async_trait;
use std::sync::Arc;

/// Signature for grounded instruction proposal (MIPRO style).
fn grounded_propose_signature() -> Signature {
    Signature::new("grounded_propose")
        .with_instruction(
            "Propose an instruction for the task, grounded in the dataset summary and examples.",
        )
        .input("dataset_summary", Some("Summary of the dataset"))
        .input("examples", Some("Few-shot examples"))
        .input("tip", Some("Optional user tip"))
        .output("proposed_instruction", Some("The grounded instruction"))
        .output("rationale", Some("Reasoning based on the data"))
}

/// Module to propose grounded instructions.
pub struct GroundedProposeGenerator {
    predict: Predict,
}

impl GroundedProposeGenerator {
    pub fn new(model: Arc<dyn crate::models::LanguageModel>) -> Self {
        Self {
            predict: Predict::new(grounded_propose_signature(), model),
        }
    }
}

#[async_trait]
impl Module for GroundedProposeGenerator {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        self.predict.forward(input).await
    }
}
