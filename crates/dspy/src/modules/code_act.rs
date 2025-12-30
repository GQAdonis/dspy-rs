use super::base::Module;
use super::predict::Predict;
use crate::error::Result;
use crate::primitives::{Example, Prediction};
use crate::signatures::Signature;
use async_trait::async_trait;
use std::sync::Arc;

/// CodeAct: An agent that can write and execute code.
/// This implementation currently serves as a structure/template.
/// Full implementation requires an execution environment (sandbox).
pub struct CodeAct {
    predict: Predict,
    // executor: Arc<dyn Executor>, // Future: Tool/Executor trait
}

impl CodeAct {
    pub fn new(model: Arc<dyn crate::models::LanguageModel>) -> Self {
        let signature = Signature::new("code_act")
            .with_instruction("You are an agent that can act by writing and executing Python code. Given a request, write code to solve it.")
            .input("request", Some("The user request"))
            .input("context", Some("Previous interactions or context"))
            .output("thoughts", Some("Reasoning about what code to write"))
            .output("code", Some("The code to execute"))
            .output("response", Some("Final response if task is complete"));

        Self {
            predict: Predict::new(signature, model),
        }
    }
}

#[async_trait]
impl Module for CodeAct {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        // Multi-turn loop would go here:
        // 1. Predict code
        // 2. Execute code (mocked for now)
        // 3. Append result to context
        // 4. Repeat until done

        // For now, single turn prediction
        self.predict.forward(input).await
    }
}
