# G1. Test Strategy (unit/integration/golden tests)

We will treat documentation as a behavioral contract and ensure correctness via automated tests. [18]

## 1. Guiding principles

- Write the README/spec first, then write tests that encode the spec, then implement minimal code to pass. [18]
- Break complex tasks into smaller, traceable chunks to reduce errors and improve reviewability. [7]

## 2. Test layers

### 2.1 Unit tests
- prompt formatting utilities
- signature field parsing
- metrics

### 2.2 Integration tests
- end-to-end `Predict` with a deterministic mock LM
- end-to-end `ChainOfThought` structure
- `ReAct` tool loop with a mock tool executor
- `ProgramOfThought` with a sandboxed code runner

### 2.3 Golden tests (behavior parity)
- Use upstream DSPy examples as golden specs; replay with a fixed stub LM to validate prompt compilation and parsing.

## 3. Concurrency / async correctness tests

If we implement async evaluation/optimization, ensure we avoid holding locks across `.await` in shared state patterns. [16]

## 4. Quality gates

- Tests run in CI.
- Coverage tracked (llvm-cov gate) per our project README intentions.
