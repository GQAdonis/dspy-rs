use super::Embedder;
use crate::error::{DspyError, Result};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;
use std::env;

pub struct TogetherEmbedder {
    client: Client,
    model: String,
    api_key: String,
}

impl TogetherEmbedder {
    pub fn new(api_key: Option<String>, model: Option<String>) -> Self {
        let key = api_key
            .or_else(|| env::var("TOGETHER_API_KEY").ok())
            .expect("Together API key required");
        Self {
            client: Client::new(),
            model: model.unwrap_or_else(|| "togethercomputer/m2-bert-80M-32k-retrieval".to_string()),
            api_key: key,
        }
    }
}

#[async_trait]
impl Embedder for TogetherEmbedder {
    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        let texts = vec![text.to_string()];
        let embeddings = self.embed_batch(&texts).await?;
        Ok(embeddings.into_iter().next().unwrap())
    }

    async fn embed_batch(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        let url = "https://api.together.xyz/v1/embeddings";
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
            let error_text = response.text().await.unwrap_or_default();
            return Err(DspyError::ModelCall(format!(
                "Together Embedding Error: {}",
                error_text
            )));
        }

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        // Format is OpenAI compatible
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
