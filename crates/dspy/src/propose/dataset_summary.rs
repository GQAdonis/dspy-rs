use crate::error::Result;
use crate::modules::{Module, Predict};
use crate::primitives::{Example, Prediction};
use crate::signatures::Signature;
use async_trait::async_trait;
use std::sync::Arc;

/// Signature for summarizing a dataset.
fn create_dataset_summary_signature() -> Signature {
    Signature::new("create_dataset_summary")
        .with_instruction("Summarize the following dataset to understand the task.")
        .input("examples", Some("A subset of examples from the dataset"))
        .output(
            "summary",
            Some("A detailed summary of the dataset and task"),
        )
}

/// Module to generate a summary of a dataset.
pub struct DatasetSummaryGenerator {
    predict: Predict,
}

impl DatasetSummaryGenerator {
    pub fn new(model: Arc<dyn crate::models::LanguageModel>) -> Self {
        Self {
            predict: Predict::new(create_dataset_summary_signature(), model),
        }
    }
}

#[async_trait]
impl Module for DatasetSummaryGenerator {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        self.predict.forward(input).await
    }
}
