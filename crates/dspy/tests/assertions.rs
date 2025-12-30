use async_trait::async_trait;
use dspy::primitives::Chunk;
use dspy::*;
use futures::stream::BoxStream;
use std::sync::Arc;
use std::sync::Mutex;

struct RetryModel {
    attempts: Arc<Mutex<usize>>,
}

#[async_trait]
impl LanguageModel for RetryModel {
    async fn complete(&self, req: ModelRequest) -> Result<ModelResponse> {
        let mut attempts = self.attempts.lock().unwrap();
        *attempts += 1;

        // Check if input contains feedback
        let input_content = req.messages.last().unwrap().content.clone();

        if input_content.contains("FEEDBACK: Value must be 42") {
            Ok(ModelResponse {
                content: "out: 42".into(),
                usage: None,
            })
        } else {
            Ok(ModelResponse {
                content: "out: 0".into(),
                usage: None,
            })
        }
    }

    async fn stream(&self, _req: ModelRequest) -> Result<BoxStream<'static, Result<Chunk>>> {
        todo!("RetryModel stream")
    }
}

#[tokio::test]
async fn test_assertion_retry() {
    let attempts = Arc::new(Mutex::new(0));
    let model = Arc::new(RetryModel {
        attempts: attempts.clone(),
    });

    let signature = Signature::new("Test").input("in", None).output("out", None);
    let predict = Predict::new(signature, model);

    // Assertion: Output must be "42"
    let assertion: Box<AssertionFn> = Box::new(|_input, pred| {
        if let Some(val) = pred.record.get(pred.record.fields.keys().next().unwrap()) {
            if val.as_str().unwrap_or("0") == "42" {
                Ok(())
            } else {
                Err("Value must be 42".to_string())
            }
        } else {
            Err("No output".to_string())
        }
    });

    let module = Assert::new(Arc::new(predict), assertion, 2);

    let mut record = Record::new();
    record.insert("in", "start");
    let input = Example::new(record);

    let result = module.forward(&input).await.expect("Forward failed");

    // Check result
    assert_eq!(
        result
            .record
            .fields
            .values()
            .next()
            .unwrap()
            .as_str()
            .unwrap(),
        "42"
    );

    // Check it took 2 attempts (initial + 1 retry)
    assert_eq!(*attempts.lock().unwrap(), 2);
}
