use crate::error::Result;
use crate::pmpo::phases::p4_strategy::StrategyOutput;
use crate::pmpo::sper::SperLoop;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OperationOutput {
    pub results: Vec<String>,
    pub logs: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct Phase5Operation;

#[async_trait]
impl SperLoop<StrategyOutput, OperationOutput> for Phase5Operation {
    async fn execute(&self, _input: &StrategyOutput, _plan: &str) -> Result<OperationOutput> {
        Ok(OperationOutput {
            results: vec!["success".to_string()],
            logs: vec![],
        })
    }
}
