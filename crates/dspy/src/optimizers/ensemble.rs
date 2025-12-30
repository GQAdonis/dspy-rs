use crate::error::Result;
use crate::modules::Module;
use crate::modules::aggregation::{AggregationStrategy, aggregate};
use crate::primitives::{Example, Prediction};
use async_trait::async_trait;
use futures::future::join_all;
use std::sync::Arc;

/// Ensemble module.
/// Runs multiple modules and aggregates their predictions.
pub struct Ensemble {
    pub modules: Vec<Arc<dyn Module>>,
    pub strategy: AggregationStrategy,
}

impl Ensemble {
    pub fn new(modules: Vec<Arc<dyn Module>>, strategy: AggregationStrategy) -> Self {
        Self { modules, strategy }
    }
}

#[async_trait]
impl Module for Ensemble {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        let mut futures = Vec::new();
        for m in &self.modules {
            let m = m.clone();
            let input = input.clone();
            futures.push(tokio::spawn(async move { m.forward(&input).await }));
        }

        let results = join_all(futures).await;
        let mut predictions = Vec::new();

        for res in results {
            match res {
                Ok(Ok(pred)) => predictions.push(pred),
                Ok(Err(e)) => tracing::error!("Ensemble execution error: {}", e),
                Err(e) => tracing::error!("Ensemble join error: {}", e),
            }
        }

        if predictions.is_empty() {
            return Err(crate::error::DspyError::General(
                "All ensemble modules failed".into(),
            ));
        }

        aggregate(&predictions, self.strategy.clone())
            .ok_or_else(|| crate::error::DspyError::General("Aggregation failed".into()))
    }
}
