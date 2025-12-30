use crate::error::{DspyError, Result};
use crate::primitives::Value;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

pub type ToolHandler =
    Box<dyn Fn(Vec<Value>) -> Pin<Box<dyn Future<Output = Result<Value>> + Send>> + Send + Sync>;

pub mod executor;
pub use executor::{CodeExecutor, LocalPythonExecutor};

pub struct Tool {
    pub name: String,
    pub description: String,
    pub handler: ToolHandler,
    pub parameters: Vec<String>, // simplified schema
}

impl Tool {
    pub fn new<F, Fut>(name: &str, desc: &str, handler: F) -> Self
    where
        F: Fn(Vec<Value>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Value>> + Send + 'static,
    {
        Self {
            name: name.to_string(),
            description: desc.to_string(),
            handler: Box::new(move |args| Box::pin(handler(args))),
            parameters: Vec::new(),
        }
    }
}

pub struct ToolRuntime {
    pub tools: HashMap<String, Tool>,
}

impl ToolRuntime {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
        }
    }

    pub fn register(&mut self, tool: Tool) {
        self.tools.insert(tool.name.clone(), tool);
    }

    pub async fn call(&self, name: &str, args: Vec<Value>) -> Result<Value> {
        let tool = self
            .tools
            .get(name)
            .ok_or_else(|| DspyError::ToolExecution(format!("Tool not found: {}", name)))?;

        (tool.handler)(args)
            .await
            .map_err(|e| DspyError::ToolExecution(e.to_string()))
    }
}
