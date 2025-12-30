use crate::error::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub mod anthropic;
pub mod aws_bedrock;
pub mod azure_openai;
pub mod google;
pub mod groq;
pub mod mistral;
pub mod openai;
pub mod vertex_ai;

pub use anthropic::AnthropicModel;
pub use aws_bedrock::AWSBedrockModel;
pub use azure_openai::AzureOpenAIModel;
pub use google::GoogleModel;
pub use groq::GroqModel;
pub use mistral::MistralModel;
pub use openai::OpenAIModel;
pub use vertex_ai::VertexAIModel;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRequest {
    pub messages: Vec<Message>,
    pub temperature: f32,
    pub max_tokens: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
}

use crate::primitives::{Chunk, Usage};
use futures::stream::BoxStream;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelResponse {
    pub content: String,
    pub usage: Option<Usage>,
}

#[async_trait]
pub trait LanguageModel: Send + Sync {
    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse>;
    async fn stream(&self, request: ModelRequest) -> Result<BoxStream<'static, Result<Chunk>>>;
}

pub enum Provider {
    OpenAI,
    // Anthropic,
    // ...
}
