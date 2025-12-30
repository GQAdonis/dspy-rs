# A2. Core Concepts Mapping (DSPy → Rust)

This document maps DSPy primitives into Rust types/traits with a portability-first goal.

## 1. Signatures

DSPy isolates “what should the LM do” as **signatures**, enabling the “how” to be learned/inferred. [19]

### Rust mapping
- `Signature`: a trait/object describing:
  - named input fields
  - named output fields
  - per-field descriptions
  - formatting rules for prompt compilation
  - parsing rules for model output into structured fields

We will likely support **two layers**:
1) *Static* signatures (via derive macros) for ergonomic Rust usage.
2) *Dynamic* signatures (runtime schema) for Prometheus-driven workflows where a signature can be created from a spec/artifact.

## 2. Modules

DSPy modules abstract prompting techniques (CoT, ReAct) and are generalized across signatures. [19]

### Rust mapping
- `Module` trait:
  - `forward(&self, ctx: &mut Ctx, input: Input) -> Result<Output>`
  - stores/reads “learnable params” (instructions, demos, tool policies)

Built-in modules to implement:
- `Predict` [19]
- `ChainOfThought` [19]
- `ProgramOfThought` [19]
- `ReAct` [19]

## 3. Programs (composition)

DSPy modules can be composed into larger programs. [19]

### Rust mapping
- Encourage *composition* via structs containing modules.
- Provide a `Program` helper trait for inspection/introspection (for evaluation and optimization).

## 4. Evaluation

DSPy supports an Evaluate runner which uses a devset and metric. (From upstream docs snapshot context) [19]

### Rust mapping
- `Metric` trait: `score(gold, pred) -> f64` + optional structured feedback
- `Evaluator` runner: batch evaluation with concurrency

## 5. Teleprompting / Optimization

DSPy’s MIPROv2 optimizer jointly optimizes instructions and few-shot examples using Bayesian optimization. [20]

### Rust mapping
- `Optimizer` trait: `compile(program, trainset, metric) -> compiled_program`
- Parameter “search space” representation for:
  - instructions per predictor
  - demo set selection
  - optional tool policies

## 6. Prometheus alignment

Because Prometheus emphasizes spec-first workflows and system architecture, our mapping must stay explicit, systematic, and test-driven. [1][3][18]
