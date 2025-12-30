use super::base::Module;
use crate::error::Result;
use crate::primitives::{Example, Prediction};
use async_trait::async_trait;
use std::sync::Arc;

/// A module that wraps another module and retries it if it fails.
/// This can be used for network flakes or, more powerfully, when combined with Assertions that return Err.
pub struct Retry {
    pub module: Arc<dyn Module>,
    pub max_attempts: usize,
}

impl Retry {
    pub fn new(module: Arc<dyn Module>, max_attempts: usize) -> Self {
        Self {
            module,
            max_attempts,
        }
    }
}

#[async_trait]
impl Module for Retry {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        let mut last_error = None;

        for _i in 0..self.max_attempts {
            match self.module.forward(input).await {
                Ok(prediction) => return Ok(prediction),
                Err(e) => {
                    // Log or track the retry
                    // tracing::warn!("Attempt {}/{} failed: {:?}", i + 1, self.max_attempts, e);
                    last_error = Some(e);
                    // We could implement backoff here if needed, but usually we just want to retry quickly for LM logic
                }
            }
        }

        Err(last_error.unwrap_or_else(|| {
            crate::error::DspyError::ModelCall("Retry failed with no explicit error".into())
        }))
    }
}
