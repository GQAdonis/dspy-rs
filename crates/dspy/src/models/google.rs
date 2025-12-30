use super::{LanguageModel, Message, ModelRequest, ModelResponse, Usage};
use crate::error::{DspyError, Result};
use crate::primitives::{Chunk, FinishReason};
use async_trait::async_trait;
use futures::stream::BoxStream;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::env;

#[derive(Clone)]
pub struct GoogleModel {
    pub model_name: String,
    pub api_key: String,
    pub client: Client,
}

impl GoogleModel {
    pub fn new() -> Self {
        let api_key = env::var("GOOGLE_API_KEY").expect("GOOGLE_API_KEY must be set");
        Self {
            model_name: "gemini-pro".to_string(),
            api_key,
            client: Client::new(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GoogleRequest {
    contents: Vec<GoogleContent>,
    generation_config: Option<GenerationConfig>,
}

#[derive(Serialize)]
struct GoogleContent {
    parts: Vec<GooglePart>,
    role: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GenerationConfig {
    max_output_tokens: Option<u32>,
    temperature: Option<f32>,
}

#[derive(Serialize)]
struct GooglePart {
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GoogleResponse {
    candidates: Option<Vec<Candidate>>,
    usage_metadata: Option<GoogleUsage>,
}

#[derive(Deserialize)]
struct Candidate {
    content: Option<GoogleContentResp>,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct GoogleContentResp {
    parts: Vec<GooglePartResp>,
}

#[derive(Deserialize)]
struct GooglePartResp {
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GoogleUsage {
    prompt_token_count: u32,
    candidates_token_count: u32,
    total_token_count: u32,
}

#[async_trait]
impl LanguageModel for GoogleModel {
    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse> {
        let contents: Vec<GoogleContent> = request
            .messages
            .iter()
            .map(|m| GoogleContent {
                role: if m.role == "assistant" {
                    "model".to_string()
                } else {
                    "user".to_string()
                },
                parts: vec![GooglePart {
                    text: m.content.clone(),
                }],
            })
            .collect();

        let req_body = GoogleRequest {
            contents,
            generation_config: Some(GenerationConfig {
                max_output_tokens: request.max_tokens,
                temperature: Some(request.temperature),
            }),
        };

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            self.model_name, self.api_key
        );

        let res = self
            .client
            .post(&url)
            .json(&req_body)
            .send()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        if !res.status().is_success() {
            let error_text = res.text().await.unwrap_or_default();
            return Err(DspyError::ModelCall(format!(
                "Google API error: {}",
                error_text
            )));
        }

        let body: GoogleResponse = res
            .json()
            .await
            .map_err(|e| DspyError::ModelCall(e.to_string()))?;

        let candidate = body
            .candidates
            .as_ref()
            .and_then(|c| c.first())
            .ok_or_else(|| {
                DspyError::ModelCall("No candidates returned from Google".to_string())
            })?;

        let text = candidate
            .content
            .as_ref()
            .and_then(|c| c.parts.first())
            .map(|p| p.text.clone())
            .unwrap_or_default();

        let usage = body.usage_metadata.map(|u| Usage {
            prompt_tokens: u.prompt_token_count,
            completion_tokens: u.candidates_token_count,
            total_tokens: u.total_token_count,
        });

        Ok(ModelResponse {
            content: text,
            usage,
        })
    }

    async fn stream(&self, _request: ModelRequest) -> Result<BoxStream<'static, Result<Chunk>>> {
        todo!("Implement Google/Gemini Stream")
    }
}
