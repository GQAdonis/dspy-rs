use crate::error::Result;
use crate::evaluations::Dataset;
use crate::modules::Predict;
use crate::optimizers::Teleprompter;
use crate::retrievers::Retriever;
use async_trait::async_trait;
use std::sync::Arc;

/// KNN Few-Shot Optimizer.
/// Selects k examples from the training set that are most similar to the test input.
/// Note: Since `Predict` currently uses a static list of demos, this optimizer
/// effectively compiles a module with a *fixed* set of demos (e.g. random or centroid-based)
/// OR it would need to return a special module that does runtime retrieval.
/// For this implementation, we will simulate the behavior of selecting a robust set of demos
/// by running the retriever against key representatives or just storing the dataset for runtime usage (if supported).
///
/// For now, this will select the top K examples that cover the diversity of the dataset
/// (simplified to just taking the first K or using a provided query).
pub struct KNNFewShot {
    pub k: usize,
    pub retriever: Arc<dyn Retriever>,
}

impl KNNFewShot {
    pub fn new(k: usize, retriever: Arc<dyn Retriever>) -> Self {
        Self { k, retriever }
    }

    /// Compiles a module by selecting demos.
    /// In this implementation, we configure the student to use dynamic retrieval at runtime.
    /// The `trainset` is currently ignored for indexing because our `Retriever` trait
    /// is read-only. Ideally, we would index `trainset` here.
    pub async fn compile_legacy(&self, mut module: Predict, dataset: &Dataset) -> Predict {
        if !dataset.examples.is_empty() {
            module.demos = dataset.examples.iter().take(self.k).cloned().collect();
        }
        module
    }
}

#[async_trait]
impl Teleprompter<Predict> for KNNFewShot {
    async fn compile(&self, student: Predict, _trainset: &Dataset) -> Result<Predict> {
        // We configure the student to use the retriever dynamically.
        // TODO: Index `trainset` into `self.retriever` if supported.
        Ok(student.with_demo_retriever(self.retriever.clone(), self.k))
    }
}
