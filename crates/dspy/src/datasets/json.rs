use crate::error::{DspyError, Result};
use crate::primitives::Example;
use serde_json::Value;
use std::fs::File;
use std::io::BufReader;

pub struct JsonDataset;

impl JsonDataset {
    pub fn new() -> Self {
        Self
    }

    pub fn load(path: &str) -> Result<Vec<Example>> {
        let file = File::open(path).map_err(|e| DspyError::Io(e))?;
        let reader = BufReader::new(file);
        let val: Value = serde_json::from_reader(reader).map_err(|e| DspyError::Json(e))?;

        // Expect array of objects
        match val {
            Value::Array(items) => {
                let mut examples = Vec::new();
                for item in items {
                    if let Value::Object(map) = item {
                        // Convert serde_json::Map to crate::primitives::Example (Record)
                        // This likely requires a conversion helper if types differ
                        // For now assuming Example has a from_serde_map or similar, OR we manually build it.
                        // Let's manually build using crate::primitives::Value
                        let mut record = crate::primitives::Record::new();
                        for (k, v) in map {
                            // Naive conversion: dump string?
                            // Best to convert properly.
                            let dspy_val = match v {
                                Value::String(s) => crate::primitives::Value::String(s),
                                Value::Bool(b) => crate::primitives::Value::Bool(b),
                                Value::Number(n) => {
                                    if let Some(f) = n.as_f64() {
                                        if let Some(num) = serde_json::Number::from_f64(f) {
                                            crate::primitives::Value::Number(num)
                                        } else {
                                            crate::primitives::Value::String(f.to_string())
                                        }
                                    } else {
                                        crate::primitives::Value::Number(
                                            serde_json::Number::from_f64(0.0).unwrap(),
                                        )
                                    }
                                }
                                // Simplify for now
                                _ => crate::primitives::Value::String(v.to_string()),
                            };
                            record.insert(&k, dspy_val);
                        }
                        examples.push(Example::new(record));
                    }
                }
                Ok(examples)
            }
            _ => Err(DspyError::General(
                "JSON must be an array of objects".into(),
            )),
        }
    }
}
