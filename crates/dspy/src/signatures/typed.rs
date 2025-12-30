use super::Signature;
use crate::error::{DspyError, Result};
use crate::primitives::{Example, Prediction, Record, Value};
use serde::{Deserialize, Serialize};

/// A trait for defining strongly-typed signatures.
pub trait TypedSignature: Send + Sync {
    type Input: Serialize + Send + Sync;
    type Output: for<'de> Deserialize<'de> + Send + Sync;

    /// Returns the dynamic signature definition.
    fn signature() -> Signature;

    /// Converts input to an Example.
    /// Default implementation assumes the input serializes to a flat map.
    fn to_example(input: &Self::Input) -> Result<Example> {
        let value = serde_json::to_value(input)?;
        if let serde_json::Value::Object(map) = value {
            let mut record = Record::new();
            for (k, v) in map {
                // Convert serde_json::Value to dspy::Value
                // This is a bit inefficient, we might want a direct conversion later.
                // For now, roundtrip via string or simple mapping.
                // primitives::Value supports Number, Bool, String etc.
                record.insert(k, json_value_to_dspy_value(v));
            }
            Ok(Example::new(record))
        } else {
            Err(DspyError::AdapterFormat(
                "Input must serialize to an object".into(),
            ))
        }
    }

    /// Converts prediction to Output.
    /// Default implementation looks for fields matching the Output struct.
    fn from_prediction(prediction: &Prediction) -> Result<Self::Output> {
        // Convert prediction record back to serde_json::Value
        // Then deserialize to Output
        let mut map = serde_json::Map::new();
        for (k, v) in &prediction.record.fields {
            map.insert(k.clone(), dspy_value_to_json_value(v.clone()));
        }
        let value = serde_json::Value::Object(map);
        serde_json::from_value(value).map_err(DspyError::from)
    }
}

// Helpers for value conversion
fn json_value_to_dspy_value(v: serde_json::Value) -> Value {
    match v {
        serde_json::Value::Null => Value::Null,
        serde_json::Value::Bool(b) => Value::Bool(b),
        serde_json::Value::Number(n) => Value::Number(n),
        serde_json::Value::String(s) => Value::String(s),
        serde_json::Value::Array(a) => {
            Value::Array(a.into_iter().map(json_value_to_dspy_value).collect())
        }
        serde_json::Value::Object(o) => Value::Object(
            o.into_iter()
                .map(|(k, v)| (k, json_value_to_dspy_value(v)))
                .collect(),
        ),
    }
}

fn dspy_value_to_json_value(v: Value) -> serde_json::Value {
    match v {
        Value::Null => serde_json::Value::Null,
        Value::Bool(b) => serde_json::Value::Bool(b),
        Value::Number(n) => serde_json::Value::Number(n),
        Value::String(s) => serde_json::Value::String(s),
        Value::Array(a) => {
            serde_json::Value::Array(a.into_iter().map(dspy_value_to_json_value).collect())
        }
        Value::Object(o) => serde_json::Value::Object(
            o.into_iter()
                .map(|(k, v)| (k, dspy_value_to_json_value(v)))
                .collect(),
        ),
        Value::Image { data, mime_type } => {
            let mut map = serde_json::Map::new();
            map.insert("data".to_string(), serde_json::Value::String(data));
            if let Some(mt) = mime_type {
                map.insert("mime_type".to_string(), serde_json::Value::String(mt));
            }
            serde_json::Value::Object(map)
        }
        Value::Document { content, metadata } => {
            let mut map = serde_json::Map::new();
            map.insert("content".to_string(), serde_json::Value::String(content));
            let meta_json = serde_json::Value::Object(
                metadata
                    .into_iter()
                    .map(|(k, v)| (k, dspy_value_to_json_value(v)))
                    .collect(),
            );
            map.insert("metadata".to_string(), meta_json);
            serde_json::Value::Object(map)
        }
    }
}
