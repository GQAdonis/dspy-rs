use super::base::Module;
use super::predict::Predict;
use crate::error::Result;
use crate::primitives::{Example, Prediction};
use crate::signatures::Signature;
use async_trait::async_trait;
use std::sync::Arc;

pub struct MultiChainComparison {
    predict: Predict,
}

impl MultiChainComparison {
    pub fn new(model: Arc<dyn crate::models::LanguageModel>) -> Self {
        // Defines the internal signature for comparison
        let signature = Signature::new("multi_chain_comparison")
            .with_instruction(
                "Compare the provided completions and select the best one based on reasoning.",
            )
            .input("question", Some("The question that was asked"))
            .input("context", Some("Context for the question"))
            .input("completions", Some("List of completions to evaluate"))
            .output("rationale", Some("Reasoning for selection"))
            .output("best_completion", Some("The best completion from the list"));

        Self {
            predict: Predict::new(signature, model),
        }
    }
}

#[async_trait]
impl Module for MultiChainComparison {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        // In a real implementation, we would construct a special prompt where we expand the 'completions' list
        // into the input record.
        // For now, we assume the input Example already contains the 'completions' field formatted as a string.
        self.predict.forward(input).await
    }
}
