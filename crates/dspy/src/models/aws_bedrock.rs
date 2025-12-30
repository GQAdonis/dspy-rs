use super::{LanguageModel, Message, ModelRequest, ModelResponse, Usage};
use crate::error::{DspyError, Result};
use crate::primitives::{Chunk, FinishReason};
use async_trait::async_trait;
use aws_config;
use aws_sdk_bedrockruntime;
use aws_sdk_bedrockruntime::primitives::Blob;
use futures::stream::BoxStream;
use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct AWSBedrockModel {
    client: Option<aws_sdk_bedrockruntime::Client>, // Wrap in Option to allow synchronous new() if needed, but we are making new async
    model_id: String,
}

impl AWSBedrockModel {
    pub async fn new() -> Self {
        // Load config from env
        let config = aws_config::load_defaults(aws_config::BehaviorVersion::latest()).await;
        let client = aws_sdk_bedrockruntime::Client::new(&config);
        let model_id = std::env::var("AWS_BEDROCK_MODEL_ID")
            .unwrap_or_else(|_| "anthropic.claude-3-sonnet-20240229-v1:0".to_string());
        Self {
            client: Some(client),
            model_id,
        }
    }
}

// Bedrock Claude Request/Response structures
#[derive(Serialize)]
struct BedrockClaudeRequest {
    anthropic_version: String,
    max_tokens: u32,
    messages: Vec<BedrockMessage>,
    temperature: f32,
}

#[derive(Serialize)]
struct BedrockMessage {
    role: String,
    content: Vec<BedrockContent>,
}

#[derive(Serialize)]
struct BedrockContent {
    #[serde(rename = "type")]
    content_type: String,
    text: String,
}

#[derive(Deserialize)]
struct BedrockClaudeResponse {
    content: Vec<BedrockContentResp>,
    usage: Option<BedrockUsage>,
    stop_reason: Option<String>,
}

#[derive(Deserialize)]
struct BedrockContentResp {
    text: String,
}

#[derive(Deserialize)]
struct BedrockUsage {
    input_tokens: u32,
    output_tokens: u32,
}

#[async_trait]
impl LanguageModel for AWSBedrockModel {
    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse> {
        let client = self
            .client
            .as_ref()
            .ok_or_else(|| DspyError::ModelCall("Bedrock client not initialized".to_string()))?;

        let messages: Vec<BedrockMessage> = request
            .messages
            .iter()
            .map(|m| BedrockMessage {
                role: m.role.clone(),
                content: vec![BedrockContent {
                    content_type: "text".to_string(),
                    text: m.content.clone(),
                }],
            })
            .collect();

        let req_body = BedrockClaudeRequest {
            anthropic_version: "bedrock-2023-05-31".to_string(),
            max_tokens: request.max_tokens.unwrap_or(1024),
            messages,
            temperature: request.temperature,
        };

        let body_json =
            serde_json::to_vec(&req_body).map_err(|e| DspyError::ModelCall(e.to_string()))?;
        let blob = Blob::new(body_json);

        let res = client
            .invoke_model()
            .model_id(&self.model_id)
            .body(blob)
            .send()
            .await
            .map_err(|e| DspyError::ModelCall(format!("Bedrock invoke error: {}", e)))?;

        let resp_body = res.body.into_inner();
        let resp: BedrockClaudeResponse = serde_json::from_slice(&resp_body)
            .map_err(|e| DspyError::ModelCall(format!("Bedrock parse error: {}", e)))?;

        let text = resp
            .content
            .first()
            .map(|c| c.text.clone())
            .unwrap_or_default();

        let usage = resp.usage.map(|u| Usage {
            prompt_tokens: u.input_tokens,
            completion_tokens: u.output_tokens,
            total_tokens: u.input_tokens + u.output_tokens,
        });

        Ok(ModelResponse {
            content: text,
            usage,
        })
    }

    async fn stream(&self, _request: ModelRequest) -> Result<BoxStream<'static, Result<Chunk>>> {
        todo!("Implement AWS Bedrock Stream")
    }
}
