# DSPy → dspy-rs Full Parity Plan (V2)

This document extends the existing parity plan by **fully enumerating and specifying** the plan for:

- adapters
- modules
- models (language model boundary)
- evaluation
- primitives
- signatures
- tools

It is based on the provided DSPy reference materials and the DSPy docs navigation that identifies the major surface areas. [20][21][22]

> Related doc: `docs/PORTING_DSPY_FULL_PARITY_PLAN.md` (the first parity plan draft).

---

## 1) High-level DSPy architecture we are porting

DSPy’s docs explicitly structure the system as a programming model made of **Signatures**, **Modules**, and **Adapters**, plus integrated **Tools**, **MCP**, **Evaluation**, and **Optimization** sections. [20][21][22]

This implies a layered Rust design:

1. **Core data primitives** (examples, records, traces, errors)
2. **Signatures** (I/O schema + instructions)
3. **LM boundary** (model/provider abstraction)
4. **Adapters** (formatting/parsing layer between signatures and models) [20]
5. **Modules** (composable program units like `Predict`, `ChainOfThought`, etc.) [22]
6. **Tools** (ReAct-managed tools or manual tool call handling) [21]
7. **MCP integration** (import tools from MCP servers) [21]
8. **Evaluation** (datasets + metrics + runners) [20][21]
9. **Optimization** (not expanded here beyond required integration points; see optimizer plan in v1 doc)

---

## 2) Primitives (Rust core types)

### 2.1 Example / Record / Prediction
DSPy evaluation includes “Data Handling” as a first-class concept. [20][21]

**Rust plan**
- `Example`: an immutable mapping from field name → value (input + expected output).
- `Prediction`: the model output mapping field name → value.
- `Record`: a general “typed key/value” store used as intermediate state.

Recommended shape:

- `Value`: an enum like `Null | Bool | Number | String | Array | Object | Bytes` (serde_json-compatible).
- `Fields`: `BTreeMap<String, Value>` for stable ordering.

### 2.2 Tracing / Usage
DSPy modules docs mention “How do I track LM usage?” [22]

**Rust plan**
- `Usage`: prompt tokens, completion tokens, cost (if provider supplies), latency.
- `TraceSpan`: a span per module call, adapter formatting, tool call, etc.
- `Tracer` trait: pluggable recording (no-op by default).

### 2.3 Errors
Adapters can fail due to parse/format issues and have fallback behavior. [20]

**Rust plan**
- `DspyError` with variants:
  - `AdapterParse`
  - `AdapterFormat`
  - `ModelCall`
  - `ToolExecution`
  - `Mcp`
  - `Evaluation`

---

## 3) Signatures
DSPy has a dedicated “Signatures” section in its programming docs. [20]

### 3.1 What we must support
**Minimum parity semantics** (from DSPy’s emphasis on signatures as the programming unit):
- signature name
- input fields
- output fields
- instructions

### 3.2 Rust API plan
**Two ergonomic ways** (both can exist):

1) Builder API
- `Signature::builder("MySignature").input("question").output("answer").instruction("...")...`

2) Derive macro (later)
- `#[derive(Signature)] struct MySig { ... }`

### 3.3 Acceptance criteria
- A module can reference a signature to determine formatting and parsing. [20]
- The adapter can create prompts/messages based on signature instructions. [20]

---

## 4) Models (Language Model boundary)
DSPy has an explicit “Language Models” page in the programming docs navigation, indicating a distinct layer. [20][22]

### 4.1 Rust plan: provider-agnostic LM interface
We will provide a trait that supports:
- synchronous completion
- async completion
- optionally streaming

Conceptual trait:
- `LanguageModel::complete(request) -> response`

### 4.2 Request/Response primitives
- `ModelRequest`:
  - messages (chat)
  - or text prompt
  - optional tool schema for native tool calling (because Tools docs cover “Using Native Tool Calling”). [21]

- `ModelResponse`:
  - text and/or structured tool calls
  - usage

### 4.3 Model compatibility notes
The Tools docs explicitly include “Model Compatibility” and “Adapter Behavior.” [21]

**Rust plan**
- `ModelCapabilities` struct:
  - supports_native_tool_calling: bool
  - supports_json_mode: bool
  - supports_system_messages: bool

Adapters and tools choose behavior based on capabilities. [21]

---

## 5) Adapters
DSPy docs include an Adapters page, and list adapter types including `ChatAdapter` and `JSONAdapter`. [20]

Adapters also define fallback behavior: if the ChatAdapter fails, DSPy retries using JSONAdapter. [20]

### 5.1 Adapter responsibilities
- Convert `(Signature, Example/Inputs)` to a model request.
- Convert model response back into `Prediction` (map output fields).

### 5.2 Rust API plan
- `trait Adapter { fn format(...)->ModelRequest; fn parse(...)->Result<Prediction>; }` [20]

Concrete adapters:

#### ChatAdapter
- Produces chat messages (system/user/assistant).
- Parses outputs from assistant message content.
- On parse failure, triggers retry with JSONAdapter. [20]

#### JsonAdapter
- Produces instructions forcing JSON output.
- Parses response strictly as JSON.

#### TwoStepAdapter (stretch)
DSPy has an API page for `TwoStepAdapter`. [24]

**Rust plan**
- Implement after `ChatAdapter`/`JsonAdapter`.
- A two-step pipeline: first ask for reasoning/plan, then ask for final JSON (or similar), depending on DSPy semantics in its API docs. [24]

### 5.3 Acceptance criteria
- Both ChatAdapter and JSONAdapter exist. [20]
- ChatAdapter fallback to JSONAdapter on failure is implemented and unit-tested. [20]

---

## 6) Modules
DSPy docs have a dedicated “Modules” page describing built-in modules and composition. [22]

### 6.1 Core `Module` abstraction
- `Module` is a composable unit that takes inputs and returns outputs, usually mediated via a Signature and Adapter. [22]

### 6.2 Built-in modules we must port
The DSPy Modules docs navigation implies the existence and importance of built-in modules and how to use them (e.g., `dspy.Predict` and `dspy.ChainOfThought`). [22]

The initial parity plan enumerated a list of modules visible in the DSPy modules navigation we previously captured:
- `BestOfN`
- `ChainOfThought`
- `CodeAct`
- `Module`
- `MultiChainComparison`
- `Parallel`
- `Predict`
- `ProgramOfThought`
- `ReAct`
- `Refine` [22]

**Rust plan per module (high level)**

#### Predict
- The foundational module: executes a single model call using the chosen adapter and signature. [22]

#### ChainOfThought
- Wraps Predict with a prompting strategy that yields intermediate reasoning and final answer. [22]

#### ReAct
- Exists as a module and is also emphasized in Tools docs as a “fully managed” tools approach. [21][22]

#### Parallel
- Executes multiple modules concurrently and aggregates results (requires async runtime). [22]

#### BestOfN
- Runs N candidates and selects best via scoring or comparison (ties into evaluation/metrics later). [22]

#### Refine
- Iteratively improves a prior prediction based on feedback. [22]

#### ProgramOfThought
- A specialized strategy likely involving programmatic decomposition; implement after core Predict + tool plumbing. [22]

#### CodeAct
- Agentic module that uses code execution patterns; likely depends on tool calling + sandbox integration. [22]

#### MultiChainComparison
- Generates multiple chains/answers and compares; needs structured comparison rubric and selection logic. [22]

### 6.3 Composition
Modules docs explicitly discuss composing modules into a bigger program. [22]

**Rust plan**
- Provide a `Program` or just idiomatic composition via nested module structs:
  - a module can own other modules
  - call them in `forward()`

### 6.4 Acceptance criteria
- A developer can use a built-in module similarly to `dspy.Predict` or `dspy.ChainOfThought`. [22]
- Composition is possible in Rust (module inside module). [22]

---

## 7) Tools
DSPy’s Tools documentation is explicit about two approaches:
- Approach 1: Using `dspy.ReAct` (Fully Managed)
- Approach 2: Manual Tool Handling [21]

It also covers: native tool calling, adapter behavior, configuration, model compatibility, async tools, and running async tools in sync mode. [21]

### 7.1 Tool primitives
- `Tool`: name, description, schema, handler function. [21]
- `ToolCall`: name + JSON args.
- `ToolCalls`: multiple tool calls returned by model. [21]

### 7.2 Execution runtime
- `ToolRuntime`: registry of tools + executor.

### 7.3 Fully-managed ReAct
Tools docs emphasize ReAct as a fully-managed approach. [21]

**Rust plan**
- `ReAct` module:
  - loops: model suggests tool calls → execute tools → append tool results → continue until final answer.

### 7.4 Manual tool handling
Tools docs also explicitly support manual handling. [21]

**Rust plan**
- Provide utilities for:
  - asking the model for tool calls
  - parsing them
  - returning tool results

### 7.5 Async tools and sync mode
Tools docs include both “Async Tools” and “Running Async Tools in Sync Mode.” [21]

**Rust plan**
- All tool handlers are `async fn`.
- Provide a feature-gated sync wrapper that can block on an async runtime (or require tokio).

### 7.6 Acceptance criteria
- Tools can be used via ReAct-managed approach. [21]
- Tools can be used via manual handling approach. [21]
- Support native tool calling where models support it. [21]

---

## 8) Evaluation
DSPy includes a dedicated Evaluation section with:
- Evaluation Overview
- Data Handling
- Metrics [20][21]

### 8.1 Rust plan: evaluation core
- `Dataset`: iterator over `Example`.
- `Metric`: trait evaluating `(Example, Prediction) -> f64/bool`.
- `Evaluator`: runs dataset through a module/program and aggregates metrics.

### 8.2 Data handling
Since “Data Handling” is a distinct page, we should treat it as a first-class module. [20][21]

**Rust plan**
- CSV/JSONL loaders (feature-gated).
- in-memory dataset from Vec<Example>.

### 8.3 Metrics
Since “Metrics” is a distinct page, we should provide a library of metrics. [20][21]

**Rust plan**
- exact match
- substring/contains
- numeric tolerance
- custom closure metric

### 8.4 Acceptance criteria
- Can run evaluation over a dataset and compute metrics as documented conceptually by DSPy. [20][21]

---

## 9) Deliverables: how docs map to code

This doc is the “full plan.” The next docs to add (suggested) under `docs/plan/`:

1. `docs/plan/SIGNATURES.md` (API design + examples) [20]
2. `docs/plan/ADAPTERS.md` (ChatAdapter/JsonAdapter/TwoStepAdapter + fallback tests) [20][24]
3. `docs/plan/MODULES.md` (Predict, ChainOfThought, composition, usage tracking) [22]
4. `docs/plan/TOOLS.md` (ReAct-managed + manual + native tool calling + async) [21]
5. `docs/plan/EVALUATION.md` (dataset + metrics + runner) [20][21]
6. `docs/plan/MODELS.md` (LM trait, provider impl strategy, capabilities) [20][21]

---

## 10) Status check: what exists today

The repo docs directory already contains the initial parity plan file `PORTING_DSPY_FULL_PARITY_PLAN.md`. (Local repo artifact.)

This V2 doc adds deeper specificity for adapters, modules, models, evaluation, primitives, signatures, and tools based on DSPy docs navigation. [20][21][22]
