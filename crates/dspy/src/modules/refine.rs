use super::base::Module;
use super::predict::Predict;
use crate::error::Result;
use crate::primitives::{Example, Prediction};
use crate::signatures::Signature;
use async_trait::async_trait;
use std::sync::Arc;

/// Refine: Iteratively improves an answer using critique and refinement.
pub struct Refine {
    predict_initial: Predict,
    predict_refine: Predict,
    iterations: usize,
}

impl Refine {
    pub fn new(model: Arc<dyn crate::models::LanguageModel>, iterations: usize) -> Self {
        let sig_initial = Signature::new("refine_initial")
            .with_instruction("Provide an initial answer to the question.")
            .input("question", Some("The question"))
            .output("answer", Some("Initial answer"));

        let sig_refine = Signature::new("refine_update")
            .with_instruction("Refine the answer based on the question and previous answer.")
            .input("question", Some("The question"))
            .input("existing_answer", Some("The current answer"))
            .output("refined_answer", Some("The improved answer"));

        Self {
            predict_initial: Predict::new(sig_initial, model.clone()),
            predict_refine: Predict::new(sig_refine, model),
            iterations,
        }
    }
}

#[async_trait]
impl Module for Refine {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        // Initial pass
        let text = self.predict_initial.forward(input).await?;
        let mut current_answer = text
            .record
            .get("answer")
            .ok_or_else(|| crate::error::DspyError::OutputNotFound("Missing answer".into()))?
            .as_str()
            .unwrap_or_default()
            .to_string();

        for _ in 0..self.iterations {
            let mut refine_input = input.clone();
            refine_input
                .record
                .insert("existing_answer", current_answer.clone());

            let refinement = self.predict_refine.forward(&refine_input).await?;
            if let Some(refined) = refinement.record.get("refined_answer") {
                current_answer = refined.as_str().unwrap_or_default().to_string();
            }
        }

        let mut final_pred = text;
        final_pred.record.insert("answer", current_answer);
        Ok(final_pred)
    }
}
