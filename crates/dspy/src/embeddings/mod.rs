pub mod bedrock;
pub mod config;
pub mod fastembed;
pub mod ollama;
pub mod openai;
pub mod together;

pub use bedrock::BedrockEmbedder;
pub use config::EmbeddingConfig;
pub use fastembed::FastEmbedder;
pub use ollama::OllamaEmbedder;
pub use openai::OpenAIEmbedder;
pub use together::TogetherEmbedder;

use crate::error::Result;
use async_trait::async_trait;

#[async_trait]
pub trait Embedder: Send + Sync {
    /// Embed a single text string.
    async fn embed(&self, text: &str) -> Result<Vec<f32>>;

    /// Embed a batch of text strings.
    async fn embed_batch(&self, texts: &[String]) -> Result<Vec<Vec<f32>>>;
}
