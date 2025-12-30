use crate::error::Result;
use crate::pmpo::phases::p2_context::ContextOutput;
use crate::pmpo::sper::SperLoop;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainOutput {
    pub domain_tags: Vec<String>,
    pub complexity: String,
}

#[derive(Debug, Clone, Copy)]
pub struct Phase3Domain;

#[async_trait]
impl SperLoop<ContextOutput, DomainOutput> for Phase3Domain {
    async fn execute(&self, _input: &ContextOutput, _plan: &str) -> Result<DomainOutput> {
        Ok(DomainOutput {
            domain_tags: vec!["general".to_string()],
            complexity: "low".to_string(),
        })
    }
}
