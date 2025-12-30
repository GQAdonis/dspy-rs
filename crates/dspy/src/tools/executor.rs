use crate::error::{DspyError, Result};
use async_trait::async_trait;
use std::process::Command;

#[async_trait]
pub trait CodeExecutor: Send + Sync {
    async fn execute(&self, code: &str) -> Result<String>;
}

pub struct LocalPythonExecutor;

impl LocalPythonExecutor {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl CodeExecutor for LocalPythonExecutor {
    async fn execute(&self, code: &str) -> Result<String> {
        // Simple local execution using python3
        // Note: This is insecure and for demonstration/local use only.
        // It captures stdout.
        let output = Command::new("python3")
            .arg("-c")
            .arg(code)
            .output()
            .map_err(|e| DspyError::ToolExecution(format!("Failed to spawn python: {}", e)))?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(DspyError::ToolExecution(format!(
                "Python execution failed: {}",
                stderr
            )))
        }
    }
}
