use super::base::Module;
use crate::error::Result;
use crate::primitives::{Example, Prediction};
use async_trait::async_trait;
use futures::future::join_all;
use std::sync::Arc;

/// Scoring function type
type Scorer = Box<dyn Fn(&Example, &Prediction) -> f64 + Send + Sync>;

/// Runs a module N times and returns the prediction with the highest score.
pub struct BestOfN {
    pub module: Arc<dyn Module>,
    pub n: usize,
    pub scorer: Scorer,
}

impl BestOfN {
    pub fn new<F>(module: Arc<dyn Module>, n: usize, scorer: F) -> Self
    where
        F: Fn(&Example, &Prediction) -> f64 + Send + Sync + 'static,
    {
        Self {
            module,
            n,
            scorer: Box::new(scorer),
        }
    }
}

#[async_trait]
impl Module for BestOfN {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        let mut futures = Vec::new();
        for _ in 0..self.n {
            futures.push(self.module.forward(input));
        }

        let results = join_all(futures).await;

        let mut best_pred: Option<Prediction> = None;
        let mut best_score = f64::NEG_INFINITY;

        for res in results {
            if let Ok(pred) = res {
                let score = (self.scorer)(input, &pred);
                if score > best_score {
                    best_score = score;
                    best_pred = Some(pred);
                }
            }
        }

        best_pred.ok_or_else(|| {
            crate::error::DspyError::ModelCall("All executions failed in BestOfN".into())
        })
    }
}
