use super::Adapter;
use crate::error::Result;
use crate::models::{Message, ModelRequest, ModelResponse};
use crate::primitives::{Example, Prediction, Record, Value};
use crate::signatures::{Field, Signature};

pub struct TwoStepAdapter;

impl TwoStepAdapter {
    pub fn new() -> Self {
        Self
    }
}

impl Adapter for TwoStepAdapter {
    fn format(
        &self,
        signature: &Signature,
        demos: &[Example],
        input: &Example,
    ) -> Result<ModelRequest> {
        // TwoStepAdapter adds a "Rationale" field before other outputs to encourage chain-of-thought.
        // We create a modified signature view for formatting.

        // 1. Create a "rationale" field
        let rationale_field = Field {
            name: "rationale".to_string(),
            description: Some("Reflect on the reasoning required to verify the answer".to_string()), // Default description
            prefix: Some("Rationale".to_string()),
        };

        // 2. Modify outputs list
        let mut extended_outputs = Vec::new();
        extended_outputs.push(rationale_field);
        extended_outputs.extend_from_slice(&signature.outputs);

        // 3. Format prompt (similar to ChatAdapter but with extended outputs)
        let mut messages = vec![Message {
            role: "system".to_string(),
            content: format!(
                "{}\nReflect on the reasoning required to verify the answer.",
                signature.instruction
            ),
        }];

        // Demos
        for demo in demos {
            let mut demo_input = String::new();
            for field in &signature.inputs {
                if let Some(val) = demo.record.get(&field.name) {
                    let val_str = match val {
                        Value::String(s) => s.clone(),
                        v => serde_json::to_string(v).unwrap_or_default(),
                    };
                    demo_input.push_str(&format!(
                        "{}: {}\n",
                        field.prefix.as_deref().unwrap_or(&field.name),
                        val_str
                    ));
                }
            }
            messages.push(Message {
                role: "user".to_string(),
                content: demo_input,
            });

            let mut demo_output = String::new();
            // Check if demo has "rationale"? If not, skip it or leave empty?
            // If demo doesn't have rationale, we might want to generate one or just print outputs.
            // For now, check if demo has it.
            for field in &extended_outputs {
                if let Some(val) = demo.record.get(&field.name) {
                    let val_str = match val {
                        Value::String(s) => s.clone(),
                        v => serde_json::to_string(v).unwrap_or_default(),
                    };
                    demo_output.push_str(&format!(
                        "{}: {}\n",
                        field.prefix.as_deref().unwrap_or(&field.name),
                        val_str
                    ));
                }
            }
            messages.push(Message {
                role: "assistant".to_string(),
                content: demo_output,
            });
        }

        // Current Input
        let mut content = String::new();
        for field in &signature.inputs {
            let val_str = if let Some(val) = input.record.get(&field.name) {
                match val {
                    Value::String(s) => s.clone(),
                    v => serde_json::to_string(v).unwrap_or_default(),
                }
            } else {
                "".to_string()
            };
            content.push_str(&format!(
                "{}: {}\n",
                field.prefix.as_deref().unwrap_or(&field.name),
                val_str
            ));
        }

        // Add output prefixes (including Rationale)
        content.push_str("\nRespond with:\n");
        for field in &extended_outputs {
            content.push_str(&format!(
                "{}: ...\n",
                field.prefix.as_deref().unwrap_or(&field.name)
            ));
        }

        messages.push(Message {
            role: "user".to_string(),
            content,
        });

        Ok(ModelRequest {
            messages,
            temperature: 0.0,
            max_tokens: None,
        })
    }

    fn parse(&self, signature: &Signature, response: &ModelResponse) -> Result<Prediction> {
        let mut record = Record::new();
        let content = &response.content;

        // Parse including "rationale"
        let mut extended_outputs = Vec::new();
        extended_outputs.push(Field {
            name: "rationale".to_string(),
            description: Some("".to_string()),
            prefix: Some("Rationale".to_string()),
        });
        extended_outputs.extend_from_slice(&signature.outputs);

        // Regex parsing similar to ChatAdapter
        for field in &extended_outputs {
            let prefix = field.prefix.as_deref().unwrap_or(&field.name);
            let pattern = format!("{}:", prefix);
            if let Some(idx) = content.find(&pattern) {
                let rest = &content[idx + pattern.len()..];
                let val_str = if let Some(newline_idx) = rest.find('\n') {
                    &rest[..newline_idx]
                } else {
                    rest
                };
                record.insert(&field.name, val_str.trim());
            }
        }

        // Fallback or specific logic for two-step?
        // If we found rationale but not others?
        // For now, standard parsing.

        Ok(Prediction::new(record))
    }
}
