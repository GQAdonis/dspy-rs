use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum RetrieverConfig {
    Weaviate {
        url: String,
        class_name: String,
        #[serde(default)]
        api_key: Option<String>,
        #[serde(default)]
        embedding_model: Option<String>,
    },
    Qdrant {
        url: String,
        collection_name: String,
        #[serde(default)]
        api_key: Option<String>,
    },
    SurrealDB {
        address: String,
        namespace: String,
        database: String,
        table: String,
        #[serde(default)]
        auth_user: Option<String>,
        #[serde(default)]
        auth_pass: Option<String>,
    },
    PgVector {
        url: String,
        table_name: String,
        vector_column: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum EmbeddingConfig {
    OpenAI { api_key: String, model: String },
    Local { model_name: String },
}
