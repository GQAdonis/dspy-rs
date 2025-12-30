use super::{LanguageModel, Message, ModelRequest, ModelResponse};
use crate::error::{DspyError, Result};
use crate::primitives::{Chunk, Usage};
use async_trait::async_trait;
use futures::stream::BoxStream;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Clone)]
pub struct AzureOpenAIModel {
    pub api_key: String,
    pub endpoint: String,
    pub deployment: String,
}

impl AzureOpenAIModel {
    pub fn new() -> Self {
        let api_key = env::var("AZURE_OPENAI_API_KEY").expect("AZURE_OPENAI_API_KEY must be set");
        let endpoint =
            env::var("AZURE_OPENAI_ENDPOINT").expect("AZURE_OPENAI_ENDPOINT must be set");
        let deployment =
            env::var("AZURE_OPENAI_DEPLOYMENT").unwrap_or_else(|_| "gpt-35-turbo".to_string());
        Self {
            api_key,
            endpoint,
            deployment,
        }
    }
}

// Re-using OpenAI structs since strict compatibility, but distinct impl due to headers/url
#[derive(Serialize)]
struct OpenAIChatRequest {
    messages: Vec<Message>,
    temperature: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    stream: Option<bool>,
}

#[derive(Deserialize)]
struct OpenAIChatResponse {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[async_trait]
impl LanguageModel for AzureOpenAIModel {
    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse> {
        let req_body = OpenAIChatRequest {
            messages: request.messages,
            temperature: request.temperature,
            max_tokens: request.max_tokens,
            stream: None,
        };

        // URL format: https://{endpoint}/openai/deployments/{deployment}/chat/completions?api-version=2024-02-15-preview
        let url = format!(
            "{}/openai/deployments/{}/chat/completions?api-version=2024-02-15-preview",
            self.endpoint.trim_end_matches('/'),
            self.deployment
        );

        let res = reqwest::Client::new()
            .post(&url)
            .header("api-key", &self.api_key)
            .json(&req_body)
            .send()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        if !res.status().is_success() {
            let error_text = res.text().await.unwrap_or_default();
            return Err(DspyError::ModelCall(format!(
                "Azure OpenAI API error: {}",
                error_text
            )));
        }

        let body: OpenAIChatResponse = res
            .json()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        let choice = body
            .choices
            .first()
            .ok_or_else(|| DspyError::ModelCall("No choices returned from Azure".to_string()))?;

        Ok(ModelResponse {
            content: choice.message.content.clone(),
            usage: body.usage,
        })
    }

    async fn stream(&self, _request: ModelRequest) -> Result<BoxStream<'static, Result<Chunk>>> {
        todo!("Implement Azure OpenAI Stream")
    }
}
