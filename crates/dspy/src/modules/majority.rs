use super::aggregation::{AggregationStrategy, aggregate};
use super::base::Module;
use crate::error::Result;
use crate::primitives::{Example, Prediction};
use async_trait::async_trait;
use futures::future::join_all;
use std::sync::Arc;

pub struct Majority {
    module: Arc<dyn Module>,
    k: usize,
}

impl Majority {
    pub fn new(module: Arc<dyn Module>, k: usize) -> Self {
        Self { module, k }
    }
}

#[async_trait]
impl Module for Majority {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        let mut futures = Vec::new();
        for _ in 0..self.k {
            let m = self.module.clone();
            let input = input.clone();
            futures.push(tokio::spawn(async move { m.forward(&input).await }));
        }

        let results = join_all(futures).await;
        let mut predictions = Vec::new();

        for res in results {
            match res {
                Ok(Ok(pred)) => predictions.push(pred),
                Ok(Err(e)) => tracing::error!("Majority execution error: {}", e),
                Err(e) => tracing::error!("Majority join error: {}", e),
            }
        }

        if predictions.is_empty() {
            return Err(crate::error::DspyError::General(
                "All majority votes failed".into(),
            ));
        }

        aggregate(&predictions, AggregationStrategy::MajorityVote)
            .ok_or_else(|| crate::error::DspyError::General("Aggregation failed".into()))
    }
}
