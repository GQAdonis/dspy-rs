# DSPy-RS Implementation Plan (Master Index)

We are porting the **DSPy** Python library (“program AI systems, don’t prompt them”) into a production-grade, portable Rust crate family that can run **anywhere** (CLI/server/desktop/mobile/WASM where feasible) and integrate cleanly into the **Prometheus AI** platform.

This plan is intentionally written as a *multi-document specification* so we can keep full detail without losing context; each module below is a separately reviewable/implementable unit.

---

## 0) Method: how we will specify and implement

We will follow an assessment-to-deployment workflow that starts with discovery/knowledge-base loading, then AI-assisted analysis, then specification generation, then prototyping, review/iteration, and finally a detailed plan. [2]

For complex work, we will “prompt-chain” the planning into smaller, sequential documents to improve accuracy, clarity, and traceability. [7]

We will use a test-first approach: encode expected behavior in documentation and automated tests so we can continuously verify the port remains correct. [18]

---

## 1) Plan Table of Contents (multi-file)

### A. DSPy upstream research & feature inventory
- [A1. Upstream Research Summary](./A1_upstream_research_summary.md)
- [A2. Core Concepts Mapping (Signatures / Modules / Programs / Params)](./A2_core_concepts_mapping.md)
- [A3. API Surface Inventory (what we will implement)](./A3_api_surface_inventory.md)

### B. Architecture for dspy-rs (Rust)
- [B1. Architecture & Runtime Targets](./B1_architecture_and_runtime_targets.md)
- [B2. Core Traits: LM, Retriever, Tool, Metric, Optimizer](./B2_core_traits.md)
- [B3. Data Model: Signature, Field, Example, Prediction, Trace](./B3_data_model.md)
- [B4. Execution Model: sync/async, concurrency, determinism](./B4_execution_model.md)

### C. Modules & Predictors (DSPy behavior ports)
- [C1. Predict](./C1_module_predict.md)
- [C2. ChainOfThought](./C2_module_chain_of_thought.md)
- [C3. ReAct + Tooling](./C3_module_react.md)
- [C4. ProgramOfThought + Safe Code Execution](./C4_module_program_of_thought.md)
- [C5. Retrieve / RAG patterns](./C5_module_retrieve.md)

### D. Evaluation & Metrics
- [D1. Evaluate runner (batch, parallelism)](./D1_evaluate_runner.md)
- [D2. Built-in metrics (exact match, passage match, etc.)](./D2_metrics.md)

### E. Teleprompters / Optimizers (prompt compilation)
- [E1. Teleprompt framework & parameter store](./E1_teleprompt_framework.md)
- [E2. LabeledFewShot / BootstrapFewShot](./E2_bootstrap_few_shot.md)
- [E3. MIPROv2-style optimizer (Bayesian search over instructions+demos)](./E3_mipro_v2.md)

### F. Integrating into Prometheus AI
- [F1. Prometheus Integration Targets (Orchestrator, MCP, Artifacts)](./F1_prometheus_integration_targets.md)
- [F2. Tool-driven UI forms & human-in-the-loop data capture](./F2_tool_driven_forms.md)

### G. Testing, CI, and quality gates
- [G1. Test Strategy (unit/integration/golden tests)](./G1_test_strategy.md)
- [G2. CI Gates (build/test/coverage) and release process](./G2_ci_and_release.md)

---

## 2) Progress Tracker (living)

We track progress both here and in Surreal memory (see `dspy-rs plan tracking`).

| Module | Status | Notes |
|---|---:|---|
| A1 | TODO | Pull upstream docs + identify authoritative behaviors |
| A2 | TODO | Map signatures/modules to Rust traits/types |
| A3 | TODO | Decide MVP vs full parity |
| B1-B4 | TODO | Rust crate architecture & execution model |
| C1-C5 | TODO | Core modules parity |
| D1-D2 | TODO | Evaluate + metrics |
| E1-E3 | TODO | Teleprompters/optimizers |
| F1-F2 | TODO | Prometheus integration |
| G1-G2 | TODO | Quality gates |

---

## 3) Immediate next step

We start with upstream DSPy research and a feature inventory, then synthesize into a Rust-oriented architecture. [2][7]
