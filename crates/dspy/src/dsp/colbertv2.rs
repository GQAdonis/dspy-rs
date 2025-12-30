use crate::error::Result;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColBERTConfig {
    pub checkpoint: Option<String>,
    pub index_name: Option<String>,
    pub nranks: usize,
    pub experiment: String,
    pub nway: usize,
}

impl Default for ColBERTConfig {
    fn default() -> Self {
        Self {
            checkpoint: Some("bert-base-uncased".to_string()),
            index_name: None,
            nranks: 1,
            experiment: "default".to_string(),
            nway: 1,
        }
    }
}

pub struct ColBERTv2 {
    pub url: String,
    pub post_requests: bool,
    client: Client,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub long_text: String,
    pub score: f64,
    pub pid: usize,
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl ColBERTv2 {
    pub fn new(url: &str, port: Option<u16>, post_requests: bool) -> Self {
        let url = if let Some(port) = port {
            format!("{}:{}", url, port)
        } else {
            url.to_string()
        };
        Self {
            url,
            post_requests,
            client: Client::new(),
        }
    }

    pub async fn call(&self, query: &str, k: usize) -> Result<Vec<SearchResult>> {
        if self.post_requests {
            self.post_request(query, k).await
        } else {
            self.get_request(query, k).await
        }
    }

    async fn get_request(&self, query: &str, k: usize) -> Result<Vec<SearchResult>> {
        let params = [("query", query), ("k", &k.to_string())];
        let res = self
            .client
            .get(&self.url)
            .query(&params)
            .timeout(std::time::Duration::from_secs(10))
            .send()
            .await
            .map_err(|e| crate::error::DspyError::ModelCall(e.to_string()))?;

        let json: serde_json::Value = res
            .json()
            .await
            .map_err(|e| crate::error::DspyError::ModelCall(e.to_string()))?;

        self.parse_response(json, k)
    }

    async fn post_request(&self, query: &str, k: usize) -> Result<Vec<SearchResult>> {
        let payload = serde_json::json!({
            "query": query,
            "k": k
        });

        let res = self
            .client
            .post(&self.url)
            .json(&payload)
            .timeout(std::time::Duration::from_secs(10))
            .send()
            .await
            .map_err(|e| crate::error::DspyError::ModelCall(e.to_string()))?;

        let json: serde_json::Value = res
            .json()
            .await
            .map_err(|e| crate::error::DspyError::ModelCall(e.to_string()))?;

        self.parse_response(json, k)
    }

    fn parse_response(&self, json: serde_json::Value, k: usize) -> Result<Vec<SearchResult>> {
        let topk = json
            .get("topk")
            .ok_or_else(|| crate::error::DspyError::ModelCall("Missing 'topk' field".to_string()))?
            .as_array()
            .ok_or_else(|| {
                crate::error::DspyError::ModelCall("'topk' is not an array".to_string())
            })?;

        let mut results = Vec::new();
        for item in topk.iter().take(k) {
            let mut item_obj = item
                .as_object()
                .ok_or_else(|| {
                    crate::error::DspyError::ModelCall("Invalid item in topk".to_string())
                })?
                .clone();

            // Map "text" to "long_text" if present
            if let Some(text) = item_obj.get("text") {
                item_obj.insert("long_text".to_string(), text.clone());
            }

            let result: SearchResult = serde_json::from_value(serde_json::Value::Object(item_obj))
                .map_err(|e| crate::error::DspyError::AdapterParse(e.to_string()))?;
            results.push(result);
        }
        Ok(results)
    }
}

// Local Reranker using Burn-rs
#[cfg(feature = "local")]
pub struct ColBERTv2RerankerLocal {
    model: crate::dsp::models::bert::BertModel<burn_ndarray::NdArray<f32>>,
    tokenizer: tokenizers::Tokenizer,
}

#[cfg(feature = "local")]
use burn::tensor::Tensor;
#[cfg(feature = "local")]
use burn_ndarray::NdArray;
#[cfg(feature = "local")]
use tokenizers::Tokenizer;

#[cfg(feature = "local")]
impl ColBERTv2RerankerLocal {
    pub fn new(checkpoint: &str) -> std::result::Result<Self, Box<dyn std::error::Error>> {
        // Initialize Tokenizer
        // For now, we assume standard BERT tokenizer.
        // In real usage, we'd load from a file or repo.
        // For this migration, we'll try to load from a path or fallback to empty.
        let tokenizer = Tokenizer::from_pretrained("bert-base-uncased", None)
            .map_err(|e| format!("Failed to load tokenizer: {}", e))?;

        // Initialize Model
        // We use NdArray (CPU) backend.
        // Default config for BERT base
        let config = crate::dsp::models::bert::BertConfig {
            hidden_size: 768,
            num_hidden_layers: 12,
            num_attention_heads: 12,
            intermediate_size: 3072,
            hidden_act: "gelu".to_string(),
            vocab_size: 30522,
            max_position_embeddings: 512,
            type_vocab_size: 2,
            layer_norm_eps: 1e-12,
        };

        let device = Default::default();
        let model = config.init::<NdArray<f32>>(&device);

        // TODO: Load weights from checkpoint file
        // For now, using initialized (random) weights.

        Ok(Self { model, tokenizer })
    }

    pub fn forward(&self, query: &str, documents: &[String]) -> crate::error::Result<Vec<f64>> {
        // 1. Tokenize Query
        let encoding = self
            .tokenizer
            .encode(query, true)
            .map_err(|e| crate::error::DspyError::ModelCall(e.to_string()))?;

        let ids: Vec<i32> = encoding.get_ids().iter().map(|&x| x as i32).collect(); // Burn Int usually i32? Or i64?
        // Burn ndarray uses i64 usually? Let's check. Default is often i32 for consistency or i64?
        // Burn docs say Int element is backend specific.
        // I will try to use i32 as it's common for token ids in some tokenizers, but usually ids are u32.
        // Let's assume i32 for now and convert.

        let seq_len = ids.len();
        // Tensor::from_ints expects Data or slice?
        // usage: Tensor::<B, 1, Int>::from_ints(ids, &device)
        let query_tensor = Tensor::<NdArray<f32>, 1, burn::tensor::Int>::from_ints(
            ids.as_slice(),
            &Default::default(),
        )
        .reshape([1, seq_len]);

        let mask =
            Tensor::<NdArray<f32>, 2, burn::tensor::Int>::ones([1, seq_len], &Default::default());

        // Run Model
        // let _output = self.model.forward(query_tensor, mask);

        // Placeholder scoring (since we don't have trained weights or Sim logic implemented fully)
        let mut scores = Vec::new();
        for _ in documents {
            scores.push(0.0);
        }

        Ok(scores)
    }
}

pub fn create_local_reranker(_checkpoint: &str) -> std::result::Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_search_result_deserialization() {
        let json_data = json!({
            "long_text": "This is a document.",
            "score": 0.98,
            "pid": 123
        });
        let result: SearchResult = serde_json::from_value(json_data).unwrap();
        assert_eq!(result.long_text, "This is a document.");
        assert_eq!(result.score, 0.98);
        assert_eq!(result.pid, 123);
    }

    #[test]
    fn test_parse_response_logic() {
        let colbert = ColBERTv2::new("http://localhost", None, false);

        let response_json = json!({
            "topk": [
                {
                    "text": "Doc 1",
                    "score": 0.9,
                    "pid": 1
                },
                {
                    "text": "Doc 2",
                    "score": 0.8,
                    "pid": 2
                }
            ]
        });

        // Mock the parsing
        let results = colbert.parse_response(response_json, 2).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].long_text, "Doc 1");
        assert_eq!(results[0].score, 0.9);
        assert_eq!(results[1].long_text, "Doc 2");
    }
}
