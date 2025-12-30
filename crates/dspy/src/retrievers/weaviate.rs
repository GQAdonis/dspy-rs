use super::{Retriever, SearchResult};
use crate::error::Result;
use async_trait::async_trait;
use weaviate_community::WeaviateClient;
use weaviate_community::collections::query::RawQuery;

pub struct WeaviateRM {
    client: WeaviateClient,
    class_name: String,
    // Optional embedder if we need to embed query client-side
    // embedder: Option<Arc<dyn Embedder>>,
}

impl WeaviateRM {
    pub fn new(url: &str, class_name: &str, api_key: Option<&str>) -> Result<Self> {
        let mut builder = WeaviateClient::builder(url);
        if let Some(key) = api_key {
            builder = builder.with_auth_secret(key);
        }
        let client = builder
            .build()
            .map_err(|e| crate::error::DspyError::Configuration(e.to_string()))?;

        Ok(Self {
            client,
            class_name: class_name.to_string(),
        })
    }
}

#[async_trait]
impl Retriever for WeaviateRM {
    async fn retrieve(&self, query: &str, k: usize) -> Result<Vec<SearchResult>> {
        // Simple GraphQL with nearText for now
        // This assumes Weaviate handles embedding or text-based search

        let query_str = format!(
            r#"
            {{
                Get {{
                    {} (
                        limit: {}
                        nearText: {{
                            concepts: ["{}"]
                        }}
                    ) {{
                        content
                        _additional {{
                            distance
                            id
                        }}
                    }}
                }}
            }}
            "#,
            self.class_name, k, query
        );

        // WeaviateClient usually has a `query` field which is a Query struct.
        // It has a `gql` method?
        // Checking usage: client.query.get("ClassName")...
        // Or client.query.raw(query_str)?
        // Let's assume raw/gql query support.
        // If `gql` does not exist, look for `raw` or `execute`.
        // Based on search, Python has `client.query.raw`. Rust might have similar.
        // Assuming `client.query.execute(&query_str)` or just `client.query.gql(query_str)`
        // If `gql` was not found, I will try `execute`.

        let query = RawQuery::new(&query_str);
        let response = self
            .client
            .query
            .raw(query)
            .await
            .map_err(|e| crate::error::DspyError::Retrieval(e.to_string()))?;

        // Parse response... this requires inspecting the JSON structure dynamically
        // or defining a struct. For robustness, let's use dynamic parsing for now
        // as the user's schema might vary.

        // This is a placeholder implementation logic.
        // In a real scenario, we'd need to traverse response["data"]["Get"][class_name]

        let mut results = Vec::new();

        // Response is serde_json::Value
        if let Some(data) = response.get("data") {
            if let Some(get) = data.get("Get") {
                if let Some(objects) = get.get(&self.class_name) {
                    if let Some(arr) = objects.as_array() {
                        for obj in arr {
                            let text = obj
                                .get("content")
                                .and_then(|v: &serde_json::Value| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let additional = obj.get("_additional");
                            // Explicit types to fix inference
                            let score = additional
                                .and_then(|a: &serde_json::Value| a.get("distance"))
                                .and_then(|v: &serde_json::Value| v.as_f64())
                                .map(|d| 1.0 - d)
                                .unwrap_or(0.0);

                            results.push(SearchResult {
                                long_text: text,
                                score,
                                pid: None,
                            });
                        }
                    }
                }
            }
        }

        Ok(results)
    }
}
