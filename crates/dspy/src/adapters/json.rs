use super::{Adapter, ChatAdapter};
use crate::error::{DspyError, Result};
use crate::models::{ModelRequest, ModelResponse};
use crate::primitives::{Example, Prediction, Record, Value};
use crate::signatures::Signature;

pub struct JsonAdapter;

impl Adapter for JsonAdapter {
    fn format(
        &self,
        signature: &Signature,
        demos: &[Example],
        input: &Example,
    ) -> Result<ModelRequest> {
        let mut req = ChatAdapter::new().format(signature, demos, input)?;

        // Append JSON instruction to system message
        if let Some(msg) = req.messages.first_mut() {
            msg.content.push_str(
                "\nIMPORTANT: Output strictly in JSON format matching the output fields.",
            );
        }

        Ok(req)
    }

    fn parse(&self, _signature: &Signature, response: &ModelResponse) -> Result<Prediction> {
        let content = &response.content;

        // Try to find JSON block ```json ... ``` or just raw JSON
        let json_str = if let Some(start) = content.find("```json") {
            let code_start = start + 7; // Length of "```json"
            if let Some(end_offset) = content[code_start..].find("```") {
                let s = &content[code_start..code_start + end_offset];
                s.trim()
            } else {
                // No closing backticks found, take everything after ```json
                content[code_start..].trim()
            }
        } else {
            content.trim()
        };

        // strip optional ``` at end if missed
        let json_str = json_str.trim_matches('`');

        let map: std::collections::BTreeMap<String, Value> = serde_json::from_str(json_str)
            .map_err(|e| {
                DspyError::AdapterParse(format!(
                    "Failed to parse JSON: {}. Content: {}",
                    e, content
                ))
            })?;

        Ok(Prediction::new(Record { fields: map }))
    }
}
