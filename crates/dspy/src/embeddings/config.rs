use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "provider")]
pub enum EmbeddingConfig {
    #[serde(rename = "openai")]
    OpenAI {
        api_key: Option<String>,
        model: Option<String>,
    },
    #[serde(rename = "ollama")]
    Ollama {
        model: Option<String>,
        host: Option<String>,
    },
    #[serde(rename = "together")]
    Together {
        api_key: Option<String>,
        model: Option<String>,
    },
    #[serde(rename = "bedrock")]
    Bedrock {
        model_id: Option<String>,
        region: Option<String>,
    },
    #[serde(rename = "fastembed")]
    Fastembed { model_name: Option<String> },
}

impl Default for EmbeddingConfig {
    fn default() -> Self {
        Self::OpenAI {
            api_key: None,
            model: None,
        }
    }
}
