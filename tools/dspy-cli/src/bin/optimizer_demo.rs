use dspy::Value;
use dspy::*;
use std::sync::Arc;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv::dotenv().ok();
    println!("Initializing DSPy BootstrapFewShot Demo...");

    // 1. Setup Model (Teacher & Student)
    let teacher_model = Arc::new(OpenAIModel::new());
    let student_model = Arc::new(OpenAIModel::new()); // Ideally a smaller model, but same for demo

    // 2. Define Signature (Simple QA)
    let signature = Signature::new("SimpleQA")
        .with_instruction("Answer the question concisely.")
        .input("question", Some("The question"))
        .output("answer", Some("The answer"));

    // 3. Create Dataset (Small training set)
    let mut examples = Vec::new();
    // Example 1
    let mut r1 = Record::new();
    r1.insert("question", "What is the capital of France?");
    r1.insert("answer", "Paris"); // Ground truth (used for metric, though metric isn't actively checking GT in this simple bootstrap unless defined)
    examples.push(Example::new(r1));

    // Example 2
    let mut r2 = Record::new();
    r2.insert("question", "What is the largest planet?");
    r2.insert("answer", "Jupiter");
    examples.push(Example::new(r2));

    let dataset = Dataset::new(examples);

    // 4. Define Student and Teacher
    let teacher = ChainOfThought::new(signature.clone(), teacher_model.clone());
    let student = Predict::new(signature.clone(), student_model.clone());

    // 5. Define Metric (Exact Match validity check)
    fn simple_metric(_example: &Example, prediction: &Prediction) -> f64 {
        if let Some(Value::String(ans)) = prediction.record.get("answer") {
            if !ans.is_empty() { 1.0 } else { 0.0 }
        } else {
            0.0
        }
    }

    let metric: Metric = simple_metric;

    // 6. Compile!
    println!("Compiling...");
    let optimizer = BootstrapFewShot::new(Arc::new(teacher), metric);
    let compiled_student = optimizer.compile(student, &dataset).await;

    println!("\nCompiled Student Demos: {}", compiled_student.demos.len());
    for (i, demo) in compiled_student.demos.iter().enumerate() {
        println!(
            "Demo {}: question={:?}, answer={:?}",
            i + 1,
            demo.record.get("question"),
            demo.record.get("answer")
        );
        // CoT teacher would also add "reasoning"
        if let Some(reasoning) = demo.record.get("reasoning") {
            println!("        reasoning={:?}", reasoning);
        }
    }

    // 7. Test Compiled Student
    println!("\nTesting Compiled Student:");
    let mut test_record = Record::new();
    test_record.insert("question", "What is the capital of Japan?");
    let test_example = Example::new(test_record);

    let prediction = compiled_student.forward(&test_example).await?;
    println!("Prediction: {:?}", prediction.record.get("answer"));

    Ok(())
}
