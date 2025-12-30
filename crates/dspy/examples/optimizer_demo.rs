use dspy::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    // 1. Setup Model (using OpenAI for demo, or mock if allowed)
    // For a real runnable example, we assume env vars are set or it fails gracefully.
    let model = Arc::new(OpenAIModel::new());

    // 2. Define a simple signature (e.g., Sentiment Analysis)
    let signature = Signature::new("SentimentAnalysis")
        .input("sentence", Some("Text to analyze"))
        .output("sentiment", Some("positive, neutral, negative"));

    // 3. Create generic Predict module as the teacher
    // In a real scenario, this teacher might have some zero-shot capability or be a stronger model.
    let teacher = Predict::new(signature.clone(), model.clone());
    let teacher = Arc::new(teacher);

    // 4. Create the Optimizer
    // We want to bootstrap demos for a "student" generic predictor.
    // Metric: Simple string match check (dummy metric for demo)
    let metric = |example: &Example, pred: &Prediction| -> f64 {
        // In a real example, we'd check if the prediction matches ground truth in the example
        if let (Some(truth), Some(pred_val)) = (
            example.record.get("sentiment"),
            pred.record.get("sentiment"),
        ) {
            if truth == pred_val { 1.0 } else { 0.0 }
        } else {
            0.0
        }
    };

    let optimizer = BootstrapFewShot::new(teacher, metric);

    // 5. Create a Dataset
    let mut examples = Vec::new();
    let data = vec![
        ("I love this!", "positive"),
        ("This is terrible.", "negative"),
        ("It is okay.", "neutral"),
        ("Best day ever.", "positive"),
        ("Worst movie seen.", "negative"),
    ];

    for (text, label) in data {
        let mut r = Record::new();
        r.insert("sentence", text);
        r.insert("sentiment", label);
        examples.push(Example::new(r));
    }
    let dataset = Dataset::new(examples);

    // 6. Provide an unoptimized student
    let student = Predict::new(signature, model);

    println!("Starting optimization...");
    let optimized_student = optimizer.compile(student, &dataset).await;

    println!("Optimization complete!");
    println!("Compiled demos: {}", optimized_student.demos.len());

    // Inspect specific demos
    for (i, demo) in optimized_student.demos.iter().enumerate() {
        println!("Demo #{}: {:?}", i + 1, demo);
    }

    Ok(())
}
