# Porting DSPy (Python) → dspy-rs (Rust): Full Parity Plan

This document records the **research, planning, and specification** required to port *all* DSPy functionality from the Python library to Rust, based explicitly on the provided reference materials.

## Why this document exists

The user request is to “port ALL of the functionality that dspy provides to rust”.

Achieving “all functionality” requires a **feature inventory** and then a **traceable parity plan** that maps each DSPy surface area to a Rust crate/module/API, along with acceptance criteria.

This document also records the local project locations used:

- Project root: `/Users/gqadonis/Projects/references/dspy-rs`
- Docs root: `/Users/gqadonis/Projects/references/dspy-rs/docs`

(These are already recorded as project memory in Surreal Memory, but we also repeat them here as a local artifact.)

---

## Sources consulted (DSPy)

We used DSPy’s official documentation and upstream repository structure.

- Upstream repo layout indicates there are first-class `docs/`, `dspy/` (library), and `tests/` directories. [19]
- DSPy “Learn” docs cover the primary programming model pages: Signatures, Modules, Adapters, Tools, MCP, plus Evaluation and Optimization sections. [20][21][23]
- DSPy API reference pages for optimizers include `MIPROv2` and `GEPA`. [24]

---

## DSPy feature inventory → Rust parity requirements

This is the **minimum** inventory implied by the DSPy docs navigation and pages we have in the reference materials.

### 1) Programming model (Signatures → Modules → Adapters)

#### 1.1 Signatures
DSPy has a dedicated “Signatures” section as part of its programming model. [20]

**Rust parity requirements**
- A Rust `Signature` abstraction that can express:
  - Input vs output fields.
  - Field names.
  - Task instructions associated with the signature.
- A derive-macro or builder approach to define signatures ergonomically (Rust replacement for Python class-based definition).

#### 1.2 Modules
DSPy’s “Modules” section lists built-in modules including `BestOfN`, `ChainOfThought`, `CodeAct`, `Module`, `MultiChainComparison`, `Parallel`, `Predict`, `ProgramOfThought`, `ReAct`, and `Refine`. [23]

**Rust parity requirements**
- A core `Module` trait.
- Concrete implementations for each built-in module listed in DSPy docs. [23]
- Composition: the ability to compose multiple modules into bigger programs (explicitly called out by the modules docs). [23]
- Usage tracking (“LM usage”) is explicitly called out as something users can track. [23]

#### 1.3 Adapters
DSPy’s “Adapters” section describes where adapters fit, how to configure them, and lists adapter types including `ChatAdapter` and `JSONAdapter`. [20]

The adapters page explicitly states fallback behavior: if `ChatAdapter` fails, it automatically retries with `JSONAdapter`. [20]

**Rust parity requirements**
- A Rust `Adapter` trait with the “format → call LM → parse” lifecycle.
- Implementations:
  - `ChatAdapter`
  - `JsonAdapter`
- `ChatAdapter` automatic fallback to `JsonAdapter` on parse failures. [20]

---

### 2) Tools and agents

DSPy has a “Tools” page under programming, with two approaches:

- Approach 1: Using `dspy.ReAct` (fully managed)
- Approach 2: Manual tool handling

This is explicitly in the Tools table of contents. [20]

The Tools docs also cover:
- Native tool calling
- Adapter behavior
- Model compatibility
- Async tools
- Running async tools in sync mode
- Best practices for tool design
- Choosing between ReAct and manual handling

(all present in the tools page TOC). [20]

**Rust parity requirements**
- A `Tool` abstraction (name/description/argument schema).
- A representation of `ToolCalls` (multiple tool calls as a structured output) and a runtime for executing tools.
- A `ReAct` module implementation consistent with DSPy’s ReAct approach and parameters. [20][23]
- Support for both:
  - Native tool calling mode.
  - Manual tool call parsing/handling mode.
- Async tool execution support.

---

### 3) MCP (Model Context Protocol) tool ingestion

DSPy has a dedicated “MCP” page under programming. [21]

The MCP page covers:
- Using MCP with DSPy
- HTTP server (remote)
- Stdio server (local process)
- Tool conversion

(all present in its TOC). [21]

**Rust parity requirements**
- An MCP client integration layer.
- Support for both HTTP and stdio transports. [21]
- Tool conversion from MCP tool schemas to the Rust `Tool` representation. [21]

---

### 4) Evaluation

DSPy has a dedicated “DSPy Evaluation” section with pages:
- Evaluation Overview
- Data Handling
- Metrics

(all present in navigation). [20][21]

**Rust parity requirements**
- A dataset abstraction and loading utilities.
- A `Metric` abstraction.
- An evaluation runner (batch execution, scoring, aggregation).

---

### 5) Optimization

DSPy has a “DSPy Optimization” section with pages:
- Optimization Overview
- Optimizers

(all present in navigation). [20][21]

DSPy also has optimizer API docs for `MIPROv2`. [24]
DSPy also has optimizer API docs for `GEPA` (as visible from search results and API reference location). [20][24]

**Rust parity requirements**
- An optimizer framework (a trait like `Optimizer` / `Teleprompter`) that can “compile/optimize” a program/module.
- Implement optimizers that are explicitly part of the DSPy docs/API:
  - `MIPROv2`. [24]
  - `GEPA`. [24]

Additionally, the docs navigation implies there are multiple optimizers (the “Optimizers” section exists and lists at least GEPA in the visible nav). [20]

---

## Rust workspace mapping (where the port goes)

We will implement parity using a Cargo workspace (already present), with core concepts in `dspy-core` and user-facing re-exports in `dspy`.

This aligns with having a stable public API crate (`dspy`) and an internal/core crate (`dspy-core`).

Current workspace members:

- `crates/dspy`
- `crates/dspy-core`
- `tools/dspy-cli`

(as shown in the workspace `Cargo.toml`).

---

## Implementation sequence (dependency-driven)

The order below is chosen to satisfy the dependency chain implied by the docs: modules depend on adapters and signatures; tools/ReAct depend on modules; optimization depends on evaluation + tracing.

### Phase A — Core types
1. Implement `Signature` system (fields, instructions). [20]
2. Implement `Prediction`/`Example`/“record-like” value types to carry module I/O.

### Phase B — Adapters + LM boundary
3. Implement `Adapter` trait and the format/parse pipeline. [20]
4. Implement `ChatAdapter` and `JsonAdapter`, including fallback retry behavior. [20]
5. Implement LM interface abstraction.

### Phase C — Modules
6. Implement `Predict` first (since other modules build on it). [23]
7. Implement the remaining built-in modules listed by DSPy docs:
   - BestOfN, ChainOfThought, CodeAct, MultiChainComparison, Parallel, ProgramOfThought, ReAct, Refine. [23]
8. Add usage tracking hooks (LM usage tracking). [23]

### Phase D — Tools
9. Implement `Tool`, `ToolCall(s)` types and execution runtime. [20]
10. Implement both tool usage approaches:
    - Fully managed ReAct. [20][23]
    - Manual tool call handling. [20]
11. Implement async tool support and “sync mode” execution for compatibility. [20]

### Phase E — MCP
12. Implement MCP client integration:
    - HTTP transport
    - stdio transport
    - tool conversion
    [21]

### Phase F — Evaluation
13. Implement dataset/data handling, metrics, evaluation runner. [20][21]

### Phase G — Optimization
14. Implement optimizer framework.
15. Implement MIPROv2 optimizer. [24]
16. Implement GEPA optimizer. [24]

---

## Acceptance criteria for “full parity”

Given the constraints of the references, the **minimum testable parity bar** is:

- Every module listed in DSPy modules documentation exists as a Rust type and can be invoked. [23]
- Both adapter types exist and fallback behavior is implemented and tested. [20]
- Tools: both ReAct-managed and manual tool modes exist and can execute tools. [20]
- MCP: can connect via HTTP and stdio and convert tools. [21]
- Evaluation: can run evaluation over a dataset with metrics. [20][21]
- Optimization: MIPROv2 and GEPA exist and run against an evaluation loop. [24]

---

## Work performed in this step

### Research actions
- Consulted DSPy upstream repo structure and confirmed it contains `docs/`, `dspy/`, and `tests/` directories. [19]
- Consulted DSPy docs navigation for core programming model and feature areas (Tools, MCP, Modules, Evaluation, Optimization). [20][21][23]
- Consulted DSPy API docs for optimizer(s) including MIPROv2. [24]

### Local repo actions
- Created this documentation file under the project docs root:
  - `/Users/gqadonis/Projects/references/dspy-rs/docs/PORTING_DSPY_FULL_PARITY_PLAN.md`

No Rust code changes were made in this step; only documentation.

---

## Next concrete steps (PR-sized)

1. Create `dspy-core` modules for `signature`, `adapter`, and `lm` boundaries.
2. Implement `ChatAdapter` and `JsonAdapter` with explicit unit tests for fallback behavior. [20]
3. Implement `Predict` and then one additional module (e.g., `ChainOfThought`) as a vertical slice. [23]

