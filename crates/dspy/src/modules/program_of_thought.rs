use super::base::Module;
use super::predict::Predict;
use crate::error::Result;
use crate::primitives::{Example, Prediction};
use crate::signatures::Signature;
use async_trait::async_trait;
use std::sync::Arc;

/// Program of Thought (PoT) / Program Aided Language Models (PAL).
/// Generates code to solve a reasoning problem.
pub struct ProgramOfThought {
    predict: Predict,
}

impl ProgramOfThought {
    pub fn new(model: Arc<dyn crate::models::LanguageModel>) -> Self {
        let signature = Signature::new("program_of_thought")
            .with_instruction("Solve the reasoning problem by writing Python code. The code should print the final answer.")
            .input("question", Some("The reasoning question"))
            .output("rationale", Some("Step-by-step reasoning"))
            .output("code", Some("Python code to solve the problem"))
            .output("answer", Some("The computed answer"));

        Self {
            predict: Predict::new(signature, model),
        }
    }
}

#[async_trait]
impl Module for ProgramOfThought {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        // 1. Generate code
        let mut pred = self.predict.forward(input).await?;

        // 2. Extract code
        // We assume the model outputs logic in a block or just text.
        // Simple heuristic: extract generic ```python ... ``` or raw text if not found.
        let code_raw = pred
            .record
            .get("code")
            .and_then(|v: &crate::primitives::Value| v.as_str())
            .unwrap_or_default();
        let code = extract_code(code_raw);

        // 3. Execute code
        let executor = crate::tools::LocalPythonExecutor::new();
        let result = match crate::tools::CodeExecutor::execute(&executor, &code).await {
            Ok(res) => res,
            Err(e) => format!("Error: {}", e),
        };

        // 4. Update prediction
        pred.record.insert(
            "answer",
            crate::primitives::Value::String(result.trim().to_string()),
        );

        Ok(pred)
    }
}

fn extract_code(text: &str) -> String {
    if let Some(start) = text.find("```python") {
        if let Some(_end) = text[start..].find("```") {
            // Actually need to skip first encoded
            // naive parsing
            let content = &text[start + 9..];
            if let Some(end) = content.find("```") {
                return content[..end].to_string();
            }
        }
    }
    // fallback: clean up
    text.replace("```python", "").replace("```", "").to_string()
}
