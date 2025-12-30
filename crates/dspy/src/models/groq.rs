use super::{LanguageModel, Message, ModelRequest, ModelResponse, Usage};
use crate::error::{DspyError, Result};
use crate::primitives::{Chunk, FinishReason};
use async_trait::async_trait;
use eventsource_stream::{EventStreamError, Eventsource};
use futures::stream::{BoxStream, StreamExt};
use serde::{Deserialize, Serialize};

use std::env;

#[derive(Clone)]
pub struct GroqModel {
    pub model_name: String,
    pub api_key: String,
    pub client: reqwest::Client,
}

impl GroqModel {
    pub fn new() -> Self {
        // dotenvy::dotenv().ok(); // library shouldn't force load .env usually? matches openai impl though.
        let api_key = env::var("GROQ_API_KEY").expect("GROQ_API_KEY must be set");
        Self {
            model_name: "llama-3.1-8b-instant".to_string(), // Default Groq model
            api_key,
            client: reqwest::Client::new(),
        }
    }
}

// Re-using OpenAI structs since strict compatibility
#[derive(Serialize)]
struct OpenAIChatRequest {
    model: String,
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

#[derive(Deserialize)]
struct StreamChoice {
    delta: DeltaMessage,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct DeltaMessage {
    content: Option<String>,
}

#[derive(Deserialize)]
struct StreamResponse {
    choices: Vec<StreamChoice>,
}

#[async_trait]
impl LanguageModel for GroqModel {
    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse> {
        let req_body = OpenAIChatRequest {
            model: self.model_name.clone(),
            messages: request.messages,
            temperature: request.temperature,
            max_tokens: request.max_tokens,
            stream: None,
        };

        let res = self
            .client
            .post("https://api.groq.com/openai/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&req_body)
            .send()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        if !res.status().is_success() {
            let error_text = res.text().await.unwrap_or_default();
            return Err(DspyError::ModelCall(format!(
                "Groq API error: {}",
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
            .ok_or_else(|| DspyError::ModelCall("No choices returned from Groq".to_string()))?;

        Ok(ModelResponse {
            content: choice.message.content.clone(),
            usage: body.usage,
        })
    }

    async fn stream(&self, request: ModelRequest) -> Result<BoxStream<'static, Result<Chunk>>> {
        let req_body = OpenAIChatRequest {
            model: self.model_name.clone(),
            messages: request.messages,
            temperature: request.temperature,
            max_tokens: request.max_tokens,
            stream: Some(true),
        };

        let res = self
            .client
            .post("https://api.groq.com/openai/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.api_key))
            .json(&req_body)
            .send()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        if !res.status().is_success() {
            let error_text = res.text().await.unwrap_or_default();
            return Err(DspyError::ModelCall(format!(
                "Groq API stream error: {}",
                error_text
            )));
        }

        let stream = res.bytes_stream().eventsource().map(
            |event: std::result::Result<
                eventsource_stream::Event,
                EventStreamError<reqwest::Error>,
            >|
             -> Result<Chunk> {
                match event {
                    Ok(event) => {
                        if event.data == "[DONE]" {
                            return Ok(Chunk::Finish(FinishReason::Stop));
                        }
                        let resp: StreamResponse = serde_json::from_str(&event.data)
                            .map_err(|e| DspyError::ModelCall(format!("Parse error: {}", e)))?;

                        if let Some(choice) = resp.choices.first() {
                            if let Some(content) = &choice.delta.content {
                                return Ok(Chunk::Content(content.clone()));
                            }
                            if let Some(reason) = &choice.finish_reason {
                                let reason = match reason.as_str() {
                                    "stop" => FinishReason::Stop,
                                    "length" => FinishReason::Length,
                                    "content_filter" => FinishReason::ContentFilter,
                                    "tool_calls" => FinishReason::ToolCalls,
                                    _ => FinishReason::Other(reason.clone()),
                                };
                                return Ok(Chunk::Finish(reason));
                            }
                        }
                        Ok(Chunk::Content("".to_string()))
                    }
                    Err(e) => Err(DspyError::ModelCall(e.to_string())),
                }
            },
        );

        Ok(Box::pin(stream))
    }
}
