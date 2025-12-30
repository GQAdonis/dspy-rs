use async_trait::async_trait;
use dspy::adapters::{Adapter, ChatAdapter, TwoStepAdapter};
use dspy::error::Result;
use dspy::models::{LanguageModel, ModelRequest, ModelResponse};
use dspy::modules::{Module, Predict};
use dspy::primitives::{Chunk, Example, Prediction, Record, Value};
use dspy::signatures::Signature;
use futures::stream::BoxStream;
use std::sync::Arc;

// MockModel for testing without real APIs
pub struct MockModel {
    pub response: String,
}

#[async_trait]
impl LanguageModel for MockModel {
    async fn complete(&self, _request: ModelRequest) -> Result<ModelResponse> {
        Ok(ModelResponse {
            content: self.response.clone(),
            usage: None,
        })
    }

    async fn stream(&self, _request: ModelRequest) -> Result<BoxStream<'static, Result<Chunk>>> {
        Err(dspy::error::DspyError::ModelCall(
            "Streaming not implemented in MockModel".into(),
        ))
    }
}

#[tokio::test]
async fn test_chat_adapter_format_and_parse() {
    let adapter = ChatAdapter::new();
    let signature = Signature::new("Sentiment")
        .with_instruction("Predict the sentiment.")
        .input("sentence", Some("The input sentence"))
        .output("sentiment", Some("The predicted sentiment"));

    let mut record = Record::new();
    record.insert("sentence", "I love this product!");
    let input = Example::new(record);

    let mut demo_record = Record::new();
    demo_record.insert("sentence", "This is bad");
    demo_record.insert("sentiment", "negative");
    let demos = vec![Example::new(demo_record)];

    // Test formatting
    let req = adapter.format(&signature, &demos, &input).unwrap();
    assert_eq!(req.messages[0].role, "system");
    assert_eq!(req.messages[0].content, "Predict the sentiment.");
    assert_eq!(req.messages[1].role, "user"); // Demo user
    assert_eq!(req.messages[2].role, "assistant"); // Demo assistant
    assert_eq!(req.messages[3].role, "user"); // Final user prompt

    // Test parsing
    let response = ModelResponse {
        content: "sentiment: positive".to_string(),
        usage: None,
    };
    let pred = adapter.parse(&signature, &response).unwrap();
    assert_eq!(
        pred.record.get("sentiment").unwrap().as_str().unwrap(),
        "positive"
    );
}

#[tokio::test]
async fn test_two_step_adapter_format_and_parse() {
    let adapter = TwoStepAdapter::new();
    let signature = Signature::new("Sentiment")
        .with_instruction("Predict the sentiment.")
        .input("sentence", Some("The input sentence"))
        .output("sentiment", Some("The predicted sentiment"));

    let mut record = Record::new();
    record.insert("sentence", "I love this product!");
    let input = Example::new(record);

    // Test formatting
    let req = adapter.format(&signature, &[], &input).unwrap();
    assert!(req.messages[0].content.contains("reasoning"));
    assert!(
        req.messages[1]
            .content
            .contains("Respond with:\nRationale: ...\nsentiment: ...")
    );

    // Test parsing
    let response = ModelResponse {
        content: "Rationale: The user is expressing delight.\nsentiment: positive".to_string(),
        usage: None,
    };
    let pred = adapter.parse(&signature, &response).unwrap();
    assert_eq!(
        pred.record.get("rationale").unwrap().as_str().unwrap(),
        "The user is expressing delight."
    );
    assert_eq!(
        pred.record.get("sentiment").unwrap().as_str().unwrap(),
        "positive"
    );
}

#[tokio::test]
async fn test_predict_module_forward() {
    let signature = Signature::new("Echo")
        .with_instruction("Echo input.")
        .input("input", Some("Text to echo"))
        .output("output", Some("Echoed text"));

    let model = Arc::new(MockModel {
        response: "output: Hello World".to_string(),
    });

    let predict = Predict::new(signature, model);
    let mut record = Record::new();
    record.insert("input", "Hello World");
    let input = Example::new(record);

    let pred: Prediction = predict.forward(&input).await.unwrap();
    assert_eq!(
        pred.record.get("output").unwrap().as_str().unwrap(),
        "Hello World"
    );
}

#[tokio::test]
async fn test_chat_adapter_fallback_parsing() {
    let adapter = ChatAdapter::new();
    let signature = Signature::new("Topic").output("label", Some("The topic label"));

    let response = ModelResponse {
        content: "Only the label value without prefix".to_string(),
        usage: None,
    };
    let pred = adapter.parse(&signature, &response).unwrap();
    assert_eq!(
        pred.record.get("label").unwrap().as_str().unwrap(),
        "Only the label value without prefix"
    );
}

#[tokio::test]
async fn test_chat_adapter_missing_input_field() {
    let adapter = ChatAdapter::new();
    let signature = Signature::new("Test").input("field1", None);
    let input = Example::new(Record::new()); // Empty record

    let res = adapter.format(&signature, &[], &input);
    assert!(res.is_err());
    if let Err(dspy::error::DspyError::AdapterFormat(msg)) = res {
        assert!(msg.contains("Missing input field: field1"));
    } else {
        panic!("Expected AdapterFormat error");
    }
}

#[tokio::test]
async fn test_json_adapter_format_and_parse() {
    let adapter = dspy::adapters::JsonAdapter;
    let signature = Signature::new("Test")
        .input("input", None)
        .output("output", None);

    let mut record = Record::new();
    record.insert("input", "test");
    let input = Example::new(record);

    // Formatting
    let req = adapter.format(&signature, &[], &input).unwrap();
    assert!(req.messages[0].content.contains("JSON"));

    // Parsing success
    let response = ModelResponse {
        content: "```json\n{\"output\": \"success\"}\n```".to_string(),
        usage: None,
    };
    let pred = adapter.parse(&signature, &response).unwrap();
    assert_eq!(
        pred.record.get("output").unwrap().as_str().unwrap(),
        "success"
    );

    // Parsing failure
    let bad_response = ModelResponse {
        content: "{ invalid json }".to_string(),
        usage: None,
    };
    assert!(adapter.parse(&signature, &bad_response).is_err());
}

#[tokio::test]
async fn test_chat_adapter_with_prefixes_and_multimodal() {
    let adapter = ChatAdapter::new();
    let signature = Signature::new("MultiModal")
        .input("image", None)
        .input("text", None)
        .output("analysis", None);

    let mut record = Record::new();
    record.insert(
        "image",
        Value::Image {
            data: "base64data".to_string(),
            mime_type: Some("image/png".to_string()),
        },
    );
    record.insert("text", "Look at this");
    let input = Example::new(record);

    let req = adapter.format(&signature, &[], &input).unwrap();
    // Verify that multi-modal values are stringified (currently they use serde_json::to_string)
    assert!(req.messages[1].content.contains("base64data"));
}

#[tokio::test]
async fn test_adapter_with_custom_prefixes() {
    let mut signature = Signature::new("Custom").input("q", None).output("a", None);

    // Manually set prefixes
    signature.inputs[0].prefix = Some("Question".to_string());
    signature.outputs[0].prefix = Some("Answer".to_string());

    let mut record = Record::new();
    record.insert("q", "2+2?");
    let input = Example::new(record);

    let adapter = ChatAdapter::new();
    let req = adapter.format(&signature, &[], &input).unwrap();
    assert!(req.messages[1].content.contains("Question: 2+2?"));
    assert!(req.messages[1].content.contains("Answer: ..."));

    let response = ModelResponse {
        content: "Answer: 4".to_string(),
        usage: None,
    };
    let pred = adapter.parse(&signature, &response).unwrap();
    assert_eq!(pred.record.get("a").unwrap().as_str().unwrap(), "4");
}

#[tokio::test]
async fn test_signature_parsing_record_insertion() {
    let mut record = Record::new();
    record.insert("key", "value");

    assert_eq!(record.get("key").unwrap().as_str().unwrap(), "value");

    let example = Example::new(record);
    // write!(f, "{:?}", self.record) in Example's Display implementation
    assert!(format!("{}", example).contains("\"key\": String(\"value\")"));
}
