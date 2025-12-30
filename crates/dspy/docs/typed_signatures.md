# Typed Signatures

DSPy-rs supports strongly-typed signatures, allowing you to define inputs and outputs using Rust structs. This provides compile-time safety and automatic serialization/deserialization.

## Defining a Typed Signature

Implement the `TypedSignature` trait:

```rust
use dspy::*;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct GenericInput {
    question: String,
}

#[derive(Serialize, Deserialize)]
struct GenericOutput {
    answer: String,
    confidence: f32,
}

struct MySignature;

impl TypedSignature for MySignature {
    type Input = GenericInput;
    type Output = GenericOutput;

    fn signature() -> Signature {
        Signature::new("MyTask")
            .input("question", Some("The user's question"))
            .output("answer", Some("The detailed answer"))
            .output("confidence", Some("Confidence score between 0.0 and 1.0"))
    }
}
```

## Using TypedPredict

Use `TypedPredict` to wrap the standard `Predict` module with type safety.

```rust
use std::sync::Arc;

let model = Arc::new(OpenAIModel::new("gpt-4o-mini", "key"));
let predictor = TypedPredict::<MySignature>::new(model)
    .with_adapter(Box::new(JsonAdapter)); // JsonAdapter is recommended for structured outputs

let input = GenericInput { question: "What is 2+2?".into() };
let result = predictor.forward(&input).await?;

println!("Answer: {}, Confidence: {}", result.answer, result.confidence);
```

## Adapters

When using typed outputs (especially numbers or nested structures), it is highly recommended to use `JsonAdapter`. The default `ChatAdapter` works best for string-only fields.
