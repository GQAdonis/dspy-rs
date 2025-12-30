use async_trait::async_trait;
use dspy::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use dspy::primitives::Chunk;
use futures::stream::BoxStream;

// 1. Define Input/Output Structs
#[derive(Serialize, Deserialize, Debug)]
struct SentimentInput {
    sentence: String,
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct SentimentOutput {
    sentiment: String,
    confidence: f32,
}

// 2. Define Typed Signature
struct SentimentSignature;

impl TypedSignature for SentimentSignature {
    type Input = SentimentInput;
    type Output = SentimentOutput;

    fn signature() -> Signature {
        Signature::new("Sentiment")
            .input("sentence", None)
            .output("sentiment", None)
            .output("confidence", None)
    }
}

// 3. Mock Model
struct MockModel;

#[async_trait]
impl LanguageModel for MockModel {
    async fn complete(&self, _req: ModelRequest) -> Result<ModelResponse> {
        // returning JSON content for JsonAdapter
        Ok(ModelResponse {
            content: r#"
            ```json
            {
                "sentiment": "positive",
                "confidence": 0.99
            }
            ```
            "#
            .into(),
            usage: None,
        })
    }

    async fn stream(&self, _req: ModelRequest) -> Result<BoxStream<'static, Result<Chunk>>> {
        todo!("MockModel stream")
    }
}

#[tokio::test]
async fn test_typed_predict_flow() {
    let model = Arc::new(MockModel);

    // Use JsonAdapter to handle typed outputs correctly
    let predictor =
        TypedPredict::<SentimentSignature>::new(model).with_adapter(Arc::new(JsonAdapter));

    let input = SentimentInput {
        sentence: "This is amazing!".to_string(),
    };

    let result = predictor.forward(&input).await.expect("Forward failed");

    assert_eq!(result.sentiment, "positive");
    assert_eq!(result.confidence, 0.99);
}
