use crate::error::Result;
use crate::evaluations::Dataset;
use crate::modules::Module;
use async_trait::async_trait;

/// Teleprompter trait for compiling/optimizing modules.
#[async_trait]
pub trait Teleprompter<M: Module>: Send + Sync {
    /// Compiles the student module using the training dataset.
    /// Returns the optimized module.
    async fn compile(&self, student: M, trainset: &Dataset) -> Result<M>;
}
