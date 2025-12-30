use super::base::Module;
use super::predict::Predict;
use crate::error::Result;
use crate::primitives::{Example, Prediction, Value};
use crate::signatures::Signature;
use crate::tools::{CodeExecutor, LocalPythonExecutor};
use async_trait::async_trait;
use std::sync::Arc;

/// Spec-Plan-Execute-Reflect (SPER) Module.
/// A predefined chain for complex reasoning and execution.
pub struct SPER {
    spec_predictor: Predict,
    plan_predictor: Predict,
    execute_predictor: Predict,
    reflect_predictor: Predict,
    executor: Box<dyn CodeExecutor>,
}

impl SPER {
    pub fn new(model: Arc<dyn crate::models::LanguageModel>) -> Self {
        // 1. Spec Signature
        let spec_sig = Signature::new("sper_spec")
            .with_instruction("Analyze the goal and generate a detailed specification.")
            .input("goal", Some("The user's goal"))
            .output("spec", Some("Detailed specification"));

        // 2. Plan Signature
        let plan_sig = Signature::new("sper_plan")
            .with_instruction("Create a step-by-step plan based on the specification.")
            .input("goal", Some("The user's goal"))
            .input("spec", Some("The detailed specification"))
            .output("plan", Some("Step-by-step plan"));

        // 3. Execute Signature (Generates Code)
        let exec_sig = Signature::new("sper_execute")
            .with_instruction(
                "Write Python code to execute the plan. The code should print the result.",
            )
            .input("goal", Some("The user's goal"))
            .input("spec", Some("The detailed specification"))
            .input("plan", Some("The plan"))
            .output("code", Some("Python code"));

        // 4. Reflect Signature
        let reflect_sig = Signature::new("sper_reflect")
            .with_instruction(
                "Analyze the execution result and provide a final answer and reflection.",
            )
            .input("goal", Some("The user's goal"))
            .input("spec", Some("The detailed specification"))
            .input("plan", Some("The plan"))
            .input("code", Some("The executed code"))
            .input("result", Some("The execution output"))
            .output("reflection", Some("Reflective analysis"))
            .output("answer", Some("Final answer"));

        Self {
            spec_predictor: Predict::new(spec_sig, model.clone()),
            plan_predictor: Predict::new(plan_sig, model.clone()),
            execute_predictor: Predict::new(exec_sig, model.clone()),
            reflect_predictor: Predict::new(reflect_sig, model),
            executor: Box::new(LocalPythonExecutor::new()),
        }
    }
}

#[async_trait]
impl Module for SPER {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        // 1. Spec
        let spec_pred = self.spec_predictor.forward(input).await?;
        let spec = spec_pred
            .record
            .get("spec")
            .cloned()
            .unwrap_or(Value::String("".into()));

        // 2. Plan
        let mut plan_input = input.clone();
        plan_input.record.insert("spec", spec.clone());
        let plan_pred = self.plan_predictor.forward(&plan_input).await?;
        let plan = plan_pred
            .record
            .get("plan")
            .cloned()
            .unwrap_or(Value::String("".into()));

        // 3. Execute (Generate Code)
        let mut exec_input = plan_input.clone();
        exec_input.record.insert("plan", plan.clone());
        let exec_pred = self.execute_predictor.forward(&exec_input).await?;

        let code_raw = exec_pred
            .record
            .get("code")
            .and_then(|v: &crate::primitives::Value| v.as_str())
            .unwrap_or_default();
        let code = extract_code(code_raw);

        // Execute Code
        let result_str = match self.executor.execute(&code).await {
            Ok(s) => s,
            Err(e) => format!("Execution Error: {}", e),
        };
        let result = Value::String(result_str);

        // 4. Reflect
        let mut reflect_input = exec_input.clone();
        reflect_input.record.insert("code", Value::String(code));
        reflect_input.record.insert("result", result);

        let final_pred = self.reflect_predictor.forward(&reflect_input).await?;

        Ok(final_pred)
    }
}

fn extract_code(text: &str) -> String {
    // Reusing naive extraction logic
    if let Some(start) = text.find("```python") {
        if let Some(_end) = text[start..].find("```") {
            // Actually need logic to find closing
            let content = &text[start + 9..]; // skip ```python
            if let Some(end_idx) = content.find("```") {
                return content[..end_idx].to_string();
            }
        }
    }
    text.replace("```python", "")
        .replace("```", "")
        .trim()
        .to_string()
}
