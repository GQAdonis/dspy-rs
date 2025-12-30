use super::{Retriever, SearchResult};
use crate::embeddings::Embedder;
use crate::error::Result;
use async_trait::async_trait;
use qdrant_client::Qdrant; // Updated import
use qdrant_client::qdrant::SearchPoints;
use std::sync::Arc;

pub struct QdrantRM {
    client: Qdrant, // Updated type
    collection_name: String,
    embedder: Arc<dyn Embedder>,
}

impl QdrantRM {
    pub fn new(client: Qdrant, collection_name: String, embedder: Arc<dyn Embedder>) -> Self {
        Self {
            client,
            collection_name,
            embedder,
        }
    }
}

#[async_trait]
impl Retriever for QdrantRM {
    async fn retrieve(&self, query: &str, k: usize) -> Result<Vec<SearchResult>> {
        let embedding = self.embedder.embed(query).await?;

        let search_points = SearchPoints {
            collection_name: self.collection_name.clone(),
            vector: embedding,
            limit: k as u64,
            with_payload: Some(true.into()),
            ..Default::default()
        };

        let response = self
            .client
            .search_points(search_points)
            .await
            .map_err(|e| crate::error::DspyError::Retrieval(e.to_string()))?;

        let mut results = Vec::new();
        for point in response.result {
            let payload = point.payload;

            // Try to find "text" or "content" field
            let mut text = String::new();
            if let Some(val) = payload.get("text").or_else(|| payload.get("content")) {
                if let Some(s) = val.kind.as_ref().and_then(|k| match k {
                    qdrant_client::qdrant::value::Kind::StringValue(s) => Some(s),
                    _ => None,
                }) {
                    text = s.clone();
                }
            }

            // Extract PID
            let pid = if let Some(id) = point.id {
                if let Some(opts) = id.point_id_options {
                    match opts {
                        qdrant_client::qdrant::point_id::PointIdOptions::Num(val) => {
                            Some(val as i64)
                        }
                        qdrant_client::qdrant::point_id::PointIdOptions::Uuid(_) => None, // UUIDs not supported for i64 PID
                    }
                } else {
                    None
                }
            } else {
                None
            };

            results.push(SearchResult {
                long_text: text,
                score: point.score as f64,
                pid,
            });
        }

        Ok(results)
    }
}
