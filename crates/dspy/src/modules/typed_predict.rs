use super::base::Module;
use super::predict::Predict;
use crate::adapters::Adapter;
use crate::error::Result;
use crate::models::LanguageModel;
use crate::primitives::Example;
use crate::signatures::TypedSignature;
use std::sync::Arc;

/// A strongly-typed wrapper around Predict.
pub struct TypedPredict<S: TypedSignature> {
    predict: Predict,
    _marker: std::marker::PhantomData<S>,
}

impl<S: TypedSignature> TypedPredict<S> {
    pub fn new(model: Arc<dyn LanguageModel>) -> Self {
        Self {
            predict: Predict::new(S::signature(), model),
            _marker: std::marker::PhantomData,
        }
    }

    /// Creates a new TypedPredict from an existing Predict module.
    /// This is useful when the Predict module has been compiled/optimized.
    pub fn from_predict(predict: Predict) -> Self {
        Self {
            predict,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn with_adapter(mut self, adapter: Arc<dyn Adapter>) -> Self {
        self.predict = self.predict.with_adapter(adapter);
        self
    }

    pub fn with_demos(mut self, demos: Vec<Example>) -> Self {
        self.predict = self.predict.with_demos(demos);
        self
    }

    pub async fn forward(&self, input: &S::Input) -> Result<S::Output> {
        let example = S::to_example(input)?;
        let prediction = self.predict.forward(&example).await?;
        S::from_prediction(&prediction)
    }
}
