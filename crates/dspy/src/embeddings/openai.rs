use super::Embedder;
use crate::error::{DspyError, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;
use std::env;

pub struct OpenAIEmbedder {
    client: Client,
    model: String,
    api_key: String,
}

impl OpenAIEmbedder {
    pub fn new(api_key: Option<String>, model: Option<String>) -> Self {
        let key = api_key
            .or_else(|| env::var("OPENAI_API_KEY").ok())
            .expect("OpenAI API key required");
        Self {
            client: Client::new(),
            model: model.unwrap_or_else(|| "text-embedding-3-small".to_string()),
            api_key: key,
        }
    }
}

#[async_trait]
impl Embedder for OpenAIEmbedder {
    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let texts = vec![text.to_string()];
        let embeddings = self.embed_batch(&texts).await?;
        Ok(embeddings.into_iter().next().unwrap())
    }

    async fn embed_batch(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        let url = "https://api.openai.com/v1/embeddings";
        let body = json!({
            "input": texts,
            "model": self.model,
        });

        let response = self
            .client
            .post(url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&body)
            .send()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        if !response.status().is_success() {
            return Err(DspyError::ModelCall(format!(
                "OpenAI Embedding Error: {}",
                response.status()
            )));
        }

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        let mut embeddings = Vec::new();
        if let Some(data) = json.get("data").and_then(|d| d.as_array()) {
            for item in data {
                if let Some(emb) = item.get("embedding").and_then(|v| v.as_array()) {
                    let vec: Vec<f32> = emb
                        .iter()
                        .filter_map(|v| v.as_f64().map(|f| f as f32))
                        .collect();
                    embeddings.push(vec);
                }
            }
        }

        Ok(embeddings)
    }
}
