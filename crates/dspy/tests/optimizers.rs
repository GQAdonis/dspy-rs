use async_trait::async_trait;
use dspy::error::Result;
use dspy::evaluations::{Dataset, Metric};
use dspy::models::{LanguageModel, ModelRequest, ModelResponse};
use dspy::modules::aggregation::AggregationStrategy;
use dspy::modules::{Module, Predict};
use dspy::optimizers::{BootstrapFewShot, COPRO, Ensemble, KNNFewShot, MIPRO, Teleprompter};
use dspy::primitives::{Example, Prediction, Record};
use dspy::retrievers::{Retriever, SearchResult};
use dspy::signatures::Signature;
use futures::stream::BoxStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

// FlexibleMockModel for complex optimization loops
pub struct FlexibleMockModel {
    pub call_count: AtomicUsize,
    pub responses: Vec<String>,
}

impl FlexibleMockModel {
    pub fn new(responses: Vec<String>) -> Self {
        Self {
            call_count: AtomicUsize::new(0),
            responses,
        }
    }
}

#[async_trait]
impl LanguageModel for FlexibleMockModel {
    async fn complete(&self, request: ModelRequest) -> Result<ModelResponse> {
        let count = self.call_count.fetch_add(1, Ordering::SeqCst);

        // If it's a proposal request (contains "proposed_instruction"), return a candidate
        let content = if request
            .messages
            .iter()
            .any(|m| m.content.contains("proposed_instruction"))
        {
            format!("proposed_instruction: Candidate {}", count)
        } else if request
            .messages
            .iter()
            .any(|m| m.content.contains("summary"))
        {
            "summary: This is a test dataset summary.".to_string()
        } else if count < self.responses.len() {
            self.responses[count].clone()
        } else {
            "output: default".to_string()
        };

        Ok(ModelResponse {
            content,
            usage: None,
        })
    }

    async fn stream(
        &self,
        _request: ModelRequest,
    ) -> Result<BoxStream<'static, Result<dspy::primitives::Chunk>>> {
        unimplemented!()
    }
}

pub fn simple_metric(_example: &Example, prediction: &Prediction) -> f64 {
    // If prediction contains "Candidate", give it a high score
    if let Some(val) = prediction.record.get("output") {
        if let Some(s) = val.as_str() {
            if s.contains("Candidate") {
                return 1.0;
            }
        }
    }
    0.0
}

#[tokio::test]
async fn test_copro_optimization() {
    let signature = Signature::new("Task")
        .with_instruction("Original instruction")
        .input("input", None)
        .output("output", None);

    let model = Arc::new(FlexibleMockModel::new(vec![
        "output: Bad".to_string(),                       // Round 0 eval
        "proposed_instruction: Candidate 0".to_string(), // Propose
        "output: Candidate Improved".to_string(),        // Round 1 eval
    ]));

    let student = Predict::new(signature, model.clone());
    let mut record = Record::new();
    record.insert("input", "test");
    let trainset = Dataset::new(vec![Example::new(record)]);

    let copro = COPRO::new(simple_metric, model.clone())
        .with_breadth(1)
        .with_depth(1);

    let compiled = copro.compile(student, &trainset).await.unwrap();
    assert!(compiled.signature.instruction.contains("Candidate"));
}

#[tokio::test]
async fn test_mipro_optimization() {
    let signature = Signature::new("Task")
        .with_instruction("Original instruction")
        .input("input", None)
        .output("output", None);

    let model = Arc::new(FlexibleMockModel::new(vec![]));

    let student = Predict::new(signature, model.clone());
    let mut record = Record::new();
    record.insert("input", "test");
    let trainset = Dataset::new(vec![Example::new(record)]);

    let mut mipro = MIPRO::new(simple_metric, model.clone()); // Breadth 5, Depth 2 default
    // Simplify for test
    mipro.breadth = 1;
    mipro.depth = 1;

    let compiled = mipro.compile(student, &trainset).await.unwrap();
    assert!(compiled.signature.instruction.contains("Candidate"));
}

#[tokio::test]
async fn test_bootstrap_few_shot() {
    let signature = Signature::new("Task")
        .input("input", None)
        .output("output", None);

    let model = Arc::new(FlexibleMockModel::new(vec![
        "output: Candidate Step 1 result".to_string(),
    ]));

    let student = Predict::new(signature.clone(), model.clone());
    let teacher = Arc::new(Predict::new(signature, model.clone()));

    let mut record = Record::new();
    record.insert("input", "example input");
    let trainset = Dataset::new(vec![Example::new(record)]);

    let mut teleprompter = BootstrapFewShot::new(teacher, simple_metric);
    teleprompter.max_demos = 1;

    let compiled = teleprompter.compile(student, &trainset).await;
    assert!(!compiled.demos.is_empty());
}

// MockRetriever for KNNFewShot test
struct MockRetriever;
#[async_trait]
impl Retriever for MockRetriever {
    async fn retrieve(&self, _query: &str, k: usize) -> Result<Vec<SearchResult>> {
        let mut results = Vec::new();
        for i in 0..k {
            results.push(SearchResult {
                long_text: format!("Demo text {}", i),
                score: 1.0,
                pid: Some(i as i64),
            });
        }
        Ok(results)
    }
}

#[tokio::test]
async fn test_knn_few_shot() {
    let signature = Signature::new("Task")
        .input("input", None)
        .output("output", None);

    let model = Arc::new(FlexibleMockModel::new(vec![]));
    let retriever = Arc::new(MockRetriever);

    let student = Predict::new(signature, model);
    let trainset = Dataset::new(vec![]);

    let knn = KNNFewShot::new(2, retriever);
    let compiled = knn.compile(student, &trainset).await.unwrap();

    assert!(compiled.demo_retriever.is_some());
    assert_eq!(compiled.demo_limit, 2);
}

#[tokio::test]
async fn test_bootstrap_few_shot_metric_failure() {
    let signature = Signature::new("Task").input("i", None).output("o", None);

    // Initial response "wrong" does not contain "Candidate", so metric returns 0.0
    // Second response "output: wrong" for the second attempt if any...
    // Actually the loop goes via dataset examples.
    let model = Arc::new(FlexibleMockModel::new(vec!["output: wrong".to_string()]));

    let student = Predict::new(signature.clone(), model.clone());
    let teacher = Arc::new(Predict::new(signature, model.clone()));

    let mut record = Record::new();
    record.insert("input", "example input");
    let trainset = Dataset::new(vec![Example::new(record)]);

    let mut teleprompter = BootstrapFewShot::new(teacher, simple_metric);
    teleprompter.max_demos = 1;

    let compiled = teleprompter.compile(student, &trainset).await;
    // Should have 0 demos because metric failed
    assert!(compiled.demos.is_empty());
}

#[tokio::test]
async fn test_ensemble_module() {
    let signature = Signature::new("Task")
        .input("i", None)
        .output("output", None);

    // Model 1: Returns "A"
    let m1 = Arc::new(FlexibleMockModel::new(vec!["output: A".to_string()]));
    let p1 = Predict::new(signature.clone(), m1);

    // Model 2: Returns "A"
    let m2 = Arc::new(FlexibleMockModel::new(vec!["output: A".to_string()]));
    let p2 = Predict::new(signature.clone(), m2);

    // Model 3: Returns "B"
    let m3 = Arc::new(FlexibleMockModel::new(vec!["output: B".to_string()]));
    let p3 = Predict::new(signature.clone(), m3);

    let modules: Vec<Arc<dyn Module>> = vec![Arc::new(p1), Arc::new(p2), Arc::new(p3)];
    let ensemble = Ensemble::new(modules, AggregationStrategy::MajorityVote);

    let mut record = Record::new();
    record.insert("i", "test");
    let input = Example::new(record);

    let pred = ensemble.forward(&input).await.unwrap();
    // Majority is "A" (2 vs 1)
    assert_eq!(pred.record.get("output").unwrap().as_str().unwrap(), "A");
}
