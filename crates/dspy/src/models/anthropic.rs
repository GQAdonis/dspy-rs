use super::{LanguageModel, Message, ModelRequest, ModelResponse, Usage};
use crate::error::{DspyError, Result};
use crate::primitives::{Chunk, FinishReason};
use async_trait::async_trait;
use eventsource_stream::{EventStreamError, Eventsource};
use futures::stream::{BoxStream, StreamExt};
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Clone)]
pub struct AnthropicModel {
    pub model_name: String,
    pub api_key: String,
    pub client: reqwest::Client,
}

impl AnthropicModel {
    pub fn new() -> Self {
        let api_key = env::var("ANTHROPIC_API_KEY").expect("ANTHROPIC_API_KEY must be set");
        Self {
            model_name: "claude-3-haiku-20240307".to_string(),
            api_key,
            client: reqwest::Client::new(),
        }
    }
}

#[derive(Serialize)]
struct AnthropicRequest {
    model: String,
    messages: Vec<AnthropicMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    max_tokens: u32,
    stream: bool,
}

#[derive(Serialize, Deserialize)]
struct AnthropicMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct AnthropicResponse {
    content: Vec<ContentBlock>,
    usage: Option<AnthropicUsage>,
}

#[derive(Deserialize)]
struct ContentBlock {
    text: String,
}

#[derive(Deserialize)]
struct AnthropicUsage {
    input_tokens: u32,
    output_tokens: u32,
}

// Stream Events
#[derive(Deserialize)]
#[serde(tag = "type")]
enum StreamEvent {
    #[serde(rename = "message_start")]
    MessageStart { message: AnthropicResponse }, // Usage usually here in message
    #[serde(rename = "content_block_delta")]
    ContentBlockDelta { delta: Delta },
    #[serde(rename = "message_stop")]
    MessageStop,
    #[serde(rename = "ping")]
    Ping,
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct Delta {
    text: String,
}

#[async_trait]
impl LanguageModel for AnthropicModel {
    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse> {
        let (system, messages) = extract_system_and_messages(request.messages);

        let req_body = AnthropicRequest {
            model: self.model_name.clone(),
            messages,
            system,
            max_tokens: request.max_tokens.unwrap_or(1024),
            stream: false,
        };

        let res = self
            .client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&req_body)
            .send()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        if !res.status().is_success() {
            let error_text = res.text().await.unwrap_or_default();
            return Err(DspyError::ModelCall(format!(
                "Anthropic API error: {}",
                error_text
            )));
        }

        let body: AnthropicResponse = res
            .json()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        let text = body
            .content
            .first()
            .map(|b| b.text.clone())
            .unwrap_or_default();

        let usage = body.usage.map(|u| Usage {
            prompt_tokens: u.input_tokens,
            completion_tokens: u.output_tokens,
            total_tokens: u.input_tokens + u.output_tokens,
        });

        Ok(ModelResponse {
            content: text,
            usage,
        })
    }

    async fn stream(&self, request: ModelRequest) -> Result<BoxStream<'static, Result<Chunk>>> {
        let (system, messages) = extract_system_and_messages(request.messages);

        let req_body = AnthropicRequest {
            model: self.model_name.clone(),
            messages,
            system,
            max_tokens: request.max_tokens.unwrap_or(1024),
            stream: true,
        };

        let res = self
            .client
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&req_body)
            .send()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        if !res.status().is_success() {
            let error_text = res.text().await.unwrap_or_default();
            return Err(DspyError::ModelCall(format!(
                "Anthropic API stream error: {}",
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
                        // Parse event data
                        let stream_event: StreamEvent = serde_json::from_str(&event.data)
                            .map_err(|e| DspyError::ModelCall(format!("Parse error: {}", e)))?;

                        match stream_event {
                            StreamEvent::ContentBlockDelta { delta } => {
                                Ok(Chunk::Content(delta.text))
                            }
                            StreamEvent::MessageStop => Ok(Chunk::Finish(FinishReason::Stop)),
                            _ => Ok(Chunk::Content("".to_string())),
                        }
                    }
                    Err(e) => Err(DspyError::ModelCall(e.to_string())),
                }
            },
        );

        Ok(Box::pin(stream))
    }
}

fn extract_system_and_messages(messages: Vec<Message>) -> (Option<String>, Vec<AnthropicMessage>) {
    let mut system_parts = Vec::new();
    let mut anthropic_msgs = Vec::new();

    for msg in messages {
        if msg.role == "system" {
            system_parts.push(msg.content);
        } else {
            anthropic_msgs.push(AnthropicMessage {
                role: msg.role,
                content: msg.content,
            });
        }
    }

    let system = if system_parts.is_empty() {
        None
    } else {
        Some(system_parts.join("\n"))
    };

    (system, anthropic_msgs)
}
