use super::{Retriever, SearchResult};
use crate::embeddings::Embedder;
use crate::error::Result;
use async_trait::async_trait;
use std::sync::Arc;
use surrealdb::engine::any::{Any, connect};
use surrealdb::{Surreal, opt::auth::Root};

pub struct SurrealRM {
    db: Surreal<Any>,
    table: String,
    embedder: Arc<dyn Embedder>,
}

impl SurrealRM {
    pub async fn new(
        address: &str,
        namespace: &str,
        database: &str,
        table: &str,
        auth_user: Option<&str>,
        auth_pass: Option<&str>,
        embedder: Arc<dyn Embedder>,
    ) -> Result<Self> {
        let db = connect(address)
            .await
            .map_err(|e| crate::error::DspyError::Retrieval(e.to_string()))?;

        if let (Some(user), Some(pass)) = (auth_user, auth_pass) {
            db.signin(Root {
                username: user,
                password: pass,
            })
            .await
            .map_err(|e| crate::error::DspyError::Retrieval(e.to_string()))?;
        }

        db.use_ns(namespace)
            .use_db(database)
            .await
            .map_err(|e| crate::error::DspyError::Retrieval(e.to_string()))?;

        Ok(Self {
            db,
            table: table.to_string(),
            embedder,
        })
    }
}

#[async_trait]
impl Retriever for SurrealRM {
    async fn retrieve(&self, query: &str, k: usize) -> Result<Vec<SearchResult>> {
        let embedding = self.embedder.embed(query).await?;

        // SurrealDB vector search syntax: <|k|>
        let sql = format!(
            "SELECT *, vector::similarity::cosine(embedding, $query_emb) AS score FROM {} ORDER BY score DESC LIMIT {}",
            self.table, k
        );

        let response = self
            .db
            .query(sql)
            .bind(("query_emb", embedding))
            .await
            .map_err(|e| crate::error::DspyError::Retrieval(e.to_string()))?;

        // Parse results
        // Assuming result structure has 'content' and 'score'
        // SurrealDB returns list of list of items

        let mut results = Vec::new();
        // Take the first result set
        let mut rows: surrealdb::Response = response;
        // Assuming `take` returns `Result<T, Error>`. We need `Vec<serde_json::Value>`?
        // Actually, surrealdb response `take` requires type inference.
        let result_rows: Vec<serde_json::Value> = rows
            .take(0)
            .map_err(|e| crate::error::DspyError::Retrieval(e.to_string()))?;

        for row in result_rows {
            let text = row
                .get("content")
                .and_then(|v: &serde_json::Value| v.as_str())
                .unwrap_or("")
                .to_string();
            let score = row
                .get("score")
                .and_then(|v: &serde_json::Value| v.as_f64())
                .unwrap_or(0.0);

            results.push(SearchResult {
                long_text: text,
                score,
                pid: None,
            });
        }

        Ok(results)
    }
}
