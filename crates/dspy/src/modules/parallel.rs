use super::aggregation::{AggregationStrategy, aggregate};
use super::base::Module;
use crate::error::Result;
use crate::primitives::{Example, Prediction};
use async_trait::async_trait;
use futures::future::join_all;
use std::sync::Arc;

/// Runs a module multiple times in parallel and aggregates the results.
pub struct Parallel {
    pub module: Arc<dyn Module>,
    pub n: usize,
    pub strategy: AggregationStrategy,
}

impl Parallel {
    pub fn new(module: Arc<dyn Module>, n: usize, strategy: AggregationStrategy) -> Self {
        Self {
            module,
            n,
            strategy,
        }
    }
}

#[async_trait]
impl Module for Parallel {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        let mut futures = Vec::new();
        for _ in 0..self.n {
            futures.push(self.module.forward(input));
        }

        let results = join_all(futures).await;

        let mut predictions = Vec::new();
        for res in results {
            if let Ok(pred) = res {
                predictions.push(pred);
            }
        }

        if predictions.is_empty() {
            return Err(crate::error::DspyError::ModelCall(
                "All parallel executions failed.".into(),
            ));
        }

        // Aggregate
        match aggregate(&predictions, self.strategy) {
            Some(p) => Ok(p),
            None => Err(crate::error::DspyError::ModelCall(
                "Aggregation failed.".into(),
            )),
        }
    }
}
