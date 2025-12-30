use crate::error::Result;
use crate::pmpo::phases::p3_domain::DomainOutput;
use crate::pmpo::sper::SperLoop;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyOutput {
    pub steps: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct Phase4Strategy;

#[async_trait]
impl SperLoop<DomainOutput, StrategyOutput> for Phase4Strategy {
    async fn execute(&self, _input: &DomainOutput, _plan: &str) -> Result<StrategyOutput> {
        Ok(StrategyOutput {
            steps: vec!["step1".to_string()],
        })
    }
}
