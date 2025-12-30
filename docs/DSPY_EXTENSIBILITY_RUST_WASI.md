# DSPy Extensibility in Rust: Traits + Macros + WASM Components (WASI)

## Purpose

DSPy is designed around composable “program” building blocks rather than ad‑hoc prompting, which implies clear integration seams between:

- **structured I/O contracts** (signatures / fields),
- **modules** that implement prompting strategies,
- **adapters** that translate between structured I/O and LM request/response formats,
- and **tool/function calling** behaviors.

This document specifies the **Rust-first extensibility model** for a DSPy-like implementation: **compile-time extensibility via traits + macros**, with an **escape hatch** to **WASM components** when logic must be delivered as code that is not known at compile time.

It also sets documentation expectations for the crate/project so this design stays maintainable over time. Public API semantics should be documented (why/why-not, panics, safety) rather than restating obvious code facts. [13]

---

## Documentation policy (project-level)

- Generate and validate Rust API docs using `cargo doc --open` (optionally `--no-deps`) as part of review and CI. [14]
- Use doc comments (`///`) for public APIs; they are compiled by `rustdoc` and support Markdown. [14]

---

## Extension points to mirror DSPy semantics

These are the minimal “seams” we should standardize because they correspond to stable roles in DSPy’s design.

### 1) Signature / Schema (structured contract)

**Role:** define the structured inputs/outputs (field names, types, instructions) for a module.

**Rust shape:**

- `trait Signature` (or `Schema`) providing field definitions, optional instruction strings, validation, and stable reflection for adapters.

### 2) Module (composable program node)

**Role:** a module is a composable unit that transforms structured inputs into structured outputs, possibly via the LM and/or tools.

**Rust shape:**

- `trait Module` with a single invocation entry point (e.g., `run(ctx, inputs) -> outputs`).

### 3) Predictor / LM Client (LM call site)

**Role:** central point that issues LM requests, handles retries/caching/streaming integration.

**Rust shape:**

- `trait LmClient` or `trait Predictor`.

### 4) Adapter (format/parse bridge)

**Role:** translate signature + inputs (+ demos) into LM messages, and parse responses back into structured fields.

**Rust shape:**

- `trait Adapter` providing `format(...) -> LmRequest` and `parse(...) -> outputs`.

### 5) Tools / Function calling

**Role:** supply callable functions to agentic modules, execute them, and feed results back into the conversation.

**Rust shape:**

- `trait Tool` (schema + invocation)
- `trait ToolExecutor` (timeouts/sandboxing/policy)
- `ToolRegistry`

### 6) Demos (few-shot examples)

**Role:** store/select demonstrations that adapters incorporate into formatted prompts.

**Rust shape:**

- `trait DemoStore` / `ExampleStore`

### 7) Streaming and run events

**Role:** surface streaming chunks and structured run events to the UI.

**Rust shape:**

- `trait RunEventSink`.

---

## How Rust replaces Python dynamism

Python’s runtime dynamism maps to three layers in this architecture:

1) **Traits** define stable contracts for each seam.
2) **Macros** provide compile-time code generation so authoring modules/adapters is ergonomic while remaining type-checked.
3) **WASM components** provide runtime-delivered implementations for cases where we must ship or load new logic without recompiling the host.

---

## Runtime extensibility: WASM components (WASI)

Use WASM components when the host must load new module/adapter/tool logic at runtime, or when code is user-authored and needs isolation.

---

## Documentation completion requirements

Documentation is considered done when it is complete and reviewed as part of the project’s success criteria. [1]
