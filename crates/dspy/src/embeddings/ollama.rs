use super::Embedder;
use crate::error::{DspyError, Result};
use async_trait::async_trait;
use ollama_rs::{Ollama, generation::embeddings::request::GenerateEmbeddingsRequest};

pub struct OllamaEmbedder {
    client: Ollama,
    model: String,
}

impl OllamaEmbedder {
    pub fn new(model: Option<String>) -> Self {
        Self {
            client: Ollama::default(),
            model: model.unwrap_or_else(|| "nomic-embed-text".to_string()),
        }
    }
}

#[async_trait]
impl Embedder for OllamaEmbedder {
    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let request = GenerateEmbeddingsRequest::new(
            self.model.clone(),
            ollama_rs::generation::embeddings::request::EmbeddingsInput::Single(text.to_string()),
        );
        let res = self
            .client
            .generate_embeddings(request)
            .await
            .map_err(|e| DspyError::ModelCall(format!("Ollama Error: {}", e)))?;

        if let Some(first) = res.embeddings.first() {
            Ok(first.iter().map(|&f| f as f32).collect())
        } else {
            Err(DspyError::ModelCall(
                "No embeddings returned by Ollama".to_string(),
            ))
        }
    }

    async fn embed_batch(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        // Ollama API is single text usually. We can parallelize.
        let mut results = Vec::new();
        for text in texts {
            results.push(self.embed(text).await?);
        }
        Ok(results)
    }
}
