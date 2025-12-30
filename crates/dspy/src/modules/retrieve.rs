use super::base::Module;
use crate::dsp::utils::settings;
use crate::error::{DspyError, Result};
use crate::primitives::{Example, Prediction, Record, Value};
use async_trait::async_trait;

/// A module that retrieves passages using the globally configured retriever.
pub struct Retrieve {
    pub k: usize,
}

impl Retrieve {
    pub fn new(k: usize) -> Self {
        Self { k }
    }
}

#[async_trait]
impl Module for Retrieve {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        // Heuristic: use the first string field in the input as the query.
        // In the future, we might want to specify which field to use.
        let query = input
            .record
            .fields
            .values()
            .find_map(|v| v.as_str())
            .ok_or_else(|| DspyError::ModelCall("Input example has no string fields".into()))?;

        let rm = {
            let settings = settings::settings();
            let rm_lock = settings.rm.read().unwrap();
            rm_lock.clone()
        };

        let rm = rm.ok_or_else(|| {
            DspyError::Configuration("No retriever configured in settings".into())
        })?;

        let results = rm.retrieve(query, self.k).await?;

        let mut prediction_record = Record::new();
        let passages: Vec<Value> = results
            .into_iter()
            .map(|r| Value::String(r.long_text))
            .collect();

        prediction_record.insert("passages", Value::Array(passages));

        Ok(Prediction::new(prediction_record))
    }
}
