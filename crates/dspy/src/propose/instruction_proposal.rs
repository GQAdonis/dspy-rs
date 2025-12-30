use crate::error::Result;
use crate::modules::{Module, Predict};
use crate::primitives::{Example, Prediction};
use crate::signatures::Signature;
use async_trait::async_trait;
use std::sync::Arc;

/// Signature for creating new instructions.
fn generate_instruction_signature() -> Signature {
    Signature::new("generate_instruction")
        .with_instruction("Propose a new, improved instruction for the task.")
        .input("basic_instruction", Some("The initial instruction"))
        .input("examples", Some("Few-shot examples of the task"))
        .input(
            "attempt_history",
            Some("Previous attempts and their scores"),
        )
        .output("proposed_instruction", Some("The new proposed instruction"))
        .output("rationale", Some("Why this instruction is better"))
}

/// Module to propose new instructions (COPRO style).
pub struct InstructionProposalGenerator {
    predict: Predict,
}

impl InstructionProposalGenerator {
    pub fn new(model: Arc<dyn crate::models::LanguageModel>) -> Self {
        Self {
            predict: Predict::new(generate_instruction_signature(), model),
        }
    }
}

#[async_trait]
impl Module for InstructionProposalGenerator {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        self.predict.forward(input).await
    }
}
