use crate::error::Result;
use crate::pmpo::phases::p1_intent::IntentSpec;
use crate::pmpo::sper::SperLoop;
use crate::primitives::Value;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextOutput {
    pub documents: Vec<Value>, // Should be Document type eventually
    pub history: Vec<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct Phase2Context;

#[async_trait]
impl SperLoop<IntentSpec, ContextOutput> for Phase2Context {
    async fn execute(&self, _input: &IntentSpec, _plan: &str) -> Result<ContextOutput> {
        // RAG Logic here
        Ok(ContextOutput {
            documents: vec![],
            history: vec![],
        })
    }
}
