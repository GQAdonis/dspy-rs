use super::Embedder;
use crate::error::{DspyError, Result};
use async_trait::async_trait;
use aws_config::BehaviorVersion;
use aws_sdk_bedrockruntime::Client;
use aws_sdk_bedrockruntime::primitives::Blob;
use serde_json::{Value, json};

pub struct BedrockEmbedder {
    client: Client,
    model_id: String,
}

impl BedrockEmbedder {
    pub async fn new(model_id: Option<String>) -> Self {
        let config = aws_config::load_defaults(BehaviorVersion::latest()).await;
        let client = Client::new(&config);
        Self {
            client,
            model_id: model_id.unwrap_or_else(|| "amazon.titan-embed-text-v1".to_string()),
        }
    }
}

#[async_trait]
impl Embedder for BedrockEmbedder {
    async fn embed(&self, text: &str) -> Result<Vec<f32>> {
        // Titan specific body
        let body = json!({
            "inputText": text
        });

        let response = self
            .client
            .invoke_model()
            .model_id(&self.model_id)
            .body(Blob::new(body.to_string()))
            .send()
            .await
            .map_err(|e| DspyError::ModelCall(format!("Bedrock Error: {}", e)))?;

        let resp_blob = response.body.into_inner();
        let resp_json: Value =
            serde_json::from_slice(&resp_blob).map_err(|e| DspyError::ModelCall(e.to_string()))?;

        // Titan response: { "embedding": [...] }
        if let Some(emb) = resp_json.get("embedding").and_then(|v| v.as_array()) {
            let vec: Vec<f32> = emb
                .iter()
                .filter_map(|v| v.as_f64().map(|f| f as f32))
                .collect();
            Ok(vec)
        } else {
            Err(DspyError::ModelCall(
                "Bedrock: No 'embedding' field in response".to_string(),
            ))
        }
    }

    async fn embed_batch(&self, texts: &[String]) -> Result<Vec<Vec<f32>>> {
        // Bedrock Titan (V1) typically doesn't support batch size > 1 in params?
        // Newer V2 works differently.
        // We'll iterate.
        let mut results = Vec::new();
        for text in texts {
            results.push(self.embed(text).await?);
        }
        Ok(results)
    }
}
