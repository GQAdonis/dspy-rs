# DSPy Optimizers

Optimizers are a core component of DSPy that allow you to automatically improve the performance of your modules. Instead of manually tuning prompts, you define a metric and let the optimizer search for better prompts or few-shot examples.

## Supported Optimizers

### BootstrapFewShot

The `BootstrapFewShot` optimizer works by generating successful examples (demos) using a teacher module and a dataset. It then selects the best demos to include in the prompt of the student module.

#### Usage

```rust
use dspy::{BootstrapFewShot, Predict, Dataset, Metric};

// 1. Define Teacher and Student (usually same module type)
let teacher = Predict::new(signature.clone(), model.clone());
let student = Predict::new(signature.clone(), model.clone());

// 2. Define a Metric
let metric: Metric = |example, prediction| {
    // Return true if prediction is good
    example.record.get("answer") == prediction.record.get("answer")
};

// 3. Create Optimizer
let optimizer = BootstrapFewShot::new(Arc::new(teacher), metric);

// 4. Compile (Optimize)
let optimized_student = optimizer.compile(student, &dataset).await;
```

#### How it works

1. Iterates through the provided `Dataset`.
2. Uses the `teacher` module to predict the output for each example.
3. Checks the prediction against the `metric`.
4. If the metric passes (returns true), the example + prediction pair is stored as a valid "demo".
5. These demos are then attached to the `student` module.

When the `student` module is run, it will include these few-shot examples in its prompt, guiding the LLM to perform better based on valid past examples.
