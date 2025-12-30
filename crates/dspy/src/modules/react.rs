use super::base::Module;
use super::predict::Predict;
use crate::error::{DspyError, Result};
use crate::models::LanguageModel;
use crate::primitives::{Example, Prediction, Value};
use crate::signatures::Signature;
use crate::tools::ToolRuntime;
use async_trait::async_trait;
use regex::Regex;
use std::sync::Arc;

/// ReAct is a more complex module that loops.
/// For this MVP, we implement a simplified ReAct that assumes a "Action" and "Observation" loop
/// based on the signature.
#[allow(dead_code)]
pub struct ReAct {
    signature: Signature,
    model: Arc<dyn LanguageModel>,
    tools: Arc<ToolRuntime>,
    max_iters: usize,
}

impl ReAct {
    pub fn new(
        signature: Signature,
        model: Arc<dyn LanguageModel>,
        tools: Arc<ToolRuntime>,
    ) -> Self {
        Self {
            signature,
            model,
            tools,
            max_iters: 5,
        }
    }
}

#[async_trait]
impl Module for ReAct {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        let mut history = String::new();
        let predictor = Predict::new(self.signature.clone(), self.model.clone());
        let action_regex = Regex::new(r"Action:\s*(\w+)\[(.*?)\]").expect("Invalid regex");

        // Clone input to modify it with history
        let mut current_input = input.clone();

        // Assuming the first input field is the main "question" or "input"
        // We will append history to it.
        // In a real DSPy, this is handled by a sophisticated Adapter or specific Signature fields (scratchpad).
        // For MVP, we append to the first string value we find.
        let input_keys: Vec<String> = current_input.record.fields.keys().cloned().collect();
        let main_key = input_keys
            .first()
            .ok_or_else(|| DspyError::ModelCall("Input example has no fields".into()))?;

        for _ in 0..self.max_iters {
            // Update input with history
            if !history.is_empty() {
                if let Some(Value::String(val)) = input.record.fields.get(main_key) {
                    let new_val = format!("{}\n\nHistory:\n{}", val, history);
                    current_input.record.insert(main_key, new_val);
                }
            }

            let prediction = predictor.forward(&current_input).await?;

            // Heuristic: generic "reasoning" or "thought" field + "answer" or arbitrary output
            // We look for "answer" to stop.
            if prediction.record.fields.contains_key("answer") {
                return Ok(prediction);
            }

            // Look for Action in any field, but likely it's in a "thought" or "reasoning" field if CoT is used,
            // or just the raw output if generic.
            // Let's inspect all string outputs for an action.
            let mut action_found = false;
            for val in prediction.record.fields.values() {
                if let Value::String(s) = val {
                    if let Some(caps) = action_regex.captures(&s) {
                        let tool_name = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                        let tool_args = caps.get(2).map(|m| m.as_str()).unwrap_or("");
                        let args_vec = vec![Value::String(tool_args.to_string())]; // Simplified arg parsing

                        // Execute tool
                        let observation = match self.tools.call(tool_name, args_vec).await {
                            Ok(res) => format!("{:?}", res),
                            Err(e) => format!("Error: {}", e),
                        };

                        history.push_str(&format!(
                            "Thought: {}\nAction: {}[{}]\nObservation: {}\n",
                            s, tool_name, tool_args, observation
                        ));
                        action_found = true;
                        break;
                    }
                }
            }

            if !action_found {
                // No action found, and no answer? Just break and return what we have?
                // Or loop again? If no action and no answer, the model might be confused or just outputting reasoning.
                // Let's assume if no action, we return the prediction as is.
                return Ok(prediction);
            }
        }

        Err(DspyError::ModelCall(
            "ReAct max iterations reached without answer".into(),
        ))
    }
}
