use super::Embedder;
use crate::error::{DspyError, Result};
use async_trait::async_trait;
use fastembed::{InitOptions, TextEmbedding}; //, EmbeddingModel};
use std::sync::Mutex;

pub struct FastEmbedder {
    model: Mutex<TextEmbedding>,
}

impl FastEmbedder {
    pub fn new(_model_name: Option<String>) -> Result<Self> {
        // Map string to EmbeddingModel enum if possible, or use default
        // Fastembed defaults to BAAI/bge-small-en-v1.5
        let opts = InitOptions::default();
        let model = TextEmbedding::try_new(opts)
            .map_err(|e| DspyError::ModelCall(format!("Fastembed init error: {}", e)))?;

        Ok(Self {
            model: Mutex::new(model),
        })
    }
}

#[async_trait]
impl Embedder for FastEmbedder {
    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let texts = vec![text];
        // Use blocking call or lock
        let mut model = self
            .model
            .lock()
            .map_err(|_| DspyError::ModelCall("Mutex poisoned".into()))?;
        let embeddings = model
            .embed(texts, None)
            .map_err(|e| DspyError::ModelCall(format!("Fastembed error: {}", e)))?;

        Ok(embeddings.into_iter().next().unwrap())
    }

    async fn embed_batch(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        let mut model = self
            .model
            .lock()
            .map_err(|_| DspyError::ModelCall("Mutex poisoned".into()))?;
        let embeddings = model
            .embed(texts.to_vec(), None)
            .map_err(|e| DspyError::ModelCall(format!("Fastembed error: {}", e)))?;
        Ok(embeddings)
    }
}
