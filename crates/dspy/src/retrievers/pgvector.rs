use super::{Retriever, SearchResult};
use crate::embeddings::Embedder;
use crate::error::Result;
use async_trait::async_trait;
use pgvector::Vector;
use sqlx::{Pool, Postgres, Row};
use std::sync::Arc;

pub struct PgVectorRM {
    pool: Pool<Postgres>,
    table_name: String,
    vector_column: String,
    content_column: String,
    embedder: Arc<dyn Embedder>,
}

impl PgVectorRM {
    pub fn new(
        pool: Pool<Postgres>,
        table_name: String,
        vector_column: String,
        content_column: String,
        embedder: Arc<dyn Embedder>,
    ) -> Self {
        Self {
            pool,
            table_name,
            vector_column,
            content_column,
            embedder,
        }
    }
}

#[async_trait]
impl Retriever for PgVectorRM {
    async fn retrieve(&self, query: &str, k: usize) -> Result<Vec<SearchResult>> {
        let embedding = self.embedder.embed(query).await?;
        let vector = Vector::from(embedding);

        // SQLX injection risk if table_name/columns are user input.
        // Assuming they are configuration values.
        // We cannot bind table names, so we must format string.

        let query_str = format!(
            "SELECT {}, {} <-> $1 AS distance FROM {} ORDER BY distance LIMIT $2",
            self.content_column, self.vector_column, self.table_name
        );

        let rows = sqlx::query(&query_str)
            .bind(vector)
            .bind(k as i32)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| crate::error::DspyError::Retrieval(e.to_string()))?;

        let mut results = Vec::new();
        for row in rows {
            let text: String = row.try_get(0).unwrap_or_default();
            let distance: f64 = row.try_get(1).unwrap_or(0.0);

            // Convert distance to score (1 - distance for cosine/euclidean usually)
            // pgvector <-> is usually L2 distance or Cosine distance depending on operator
            // <-> is L2 distance, <=> is cosine distance, <#> is negative inner product
            // Let's assume user wants similarity. If they provided <-> (L2), score = 1/(1+d) or similar?
            // For now, raw score.

            results.push(SearchResult {
                long_text: text,
                score: 1.0 - distance, // Approximation
                pid: None,
            });
        }

        Ok(results)
    }
}
