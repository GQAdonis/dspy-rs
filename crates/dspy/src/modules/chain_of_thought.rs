use super::base::Module;
use super::predict::Predict;
use crate::error::Result;
use crate::models::LanguageModel;
use crate::primitives::{Example, Prediction};
use crate::signatures::Signature;
use async_trait::async_trait;
use std::sync::Arc;

/// ChainOfThought wraps a Predict module and adds a "reasoning" step.
/// In this simplified version, it modifies the signature to add a "reasoning" output field.
pub struct ChainOfThought {
    predict: Predict,
}

impl ChainOfThought {
    pub fn new(mut signature: Signature, model: Arc<dyn LanguageModel>) -> Self {
        // Prepend "reasoning" to outputs if not present
        if !signature.outputs.iter().any(|f| f.name == "reasoning") {
            signature.outputs.insert(
                0,
                crate::signatures::Field {
                    name: "reasoning".to_string(),
                    description: Some("Think step by step".to_string()),
                    prefix: Some("Reasoning:".to_string()),
                },
            );
        }

        Self {
            predict: Predict::new(signature, model),
        }
    }
}

#[async_trait]
impl Module for ChainOfThought {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        self.predict.forward(input).await
    }
}
