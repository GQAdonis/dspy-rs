# B1 — Architecture & Runtime Targets

This document continues the `dspy-rs` port plan by specifying the architecture required to run “anywhere” and to integrate cleanly into Prometheus’s tool + memory + artifact workflows.

## Goals

1. **Portable core**: the DSPy port must compile to multiple targets and be embeddable (CLI, server, desktop, mobile, and *where feasible* WASM), without changing user code.
2. **Prometheus integration**: it must emit and consume platform-native progress events and tool calls, and support stateful runs with memory/context injection.
3. **Parity-oriented**: match DSPy’s conceptual model: programs are built from modules and signatures, and can be optimized via optimizers that compile programs into prompts/weights. [From upstream DSPy docs; see also plan A1.]

## Prometheus system constraints we must design for

### 1) Artifact-system compatibility (compile/sandbox/wrap/inject)
Prometheus’s artifact pipeline detects platform (Tauri vs Web), checks compiler availability, parses TSX, security scans, compiles, generates output, wraps in a sandbox, injects runtime, and returns HTML. [1]

**Design implication:**
- `dspy-rs` must be designed as a **pure Rust core** that can be called from the “Core” portion of this pipeline, and must also provide a minimal JS/WASM boundary when running in-browser.
- For Prometheus Studio (Tauri), `dspy-rs` should be callable directly in-process.

### 2) Tool execution with streaming + memory context
Prometheus’s Spec/Plan/Execute tool flow is explicitly streaming: the client receives “reasoning-start”, “reasoning-delta” progress updates, and “reasoning-end”, while the system performs context extraction, memory lookup, and tool execution, then stores results and updates memory. [2]

**Design implication:**
- `dspy-rs` must surface a **stream of structured events** during execution/optimization.
- `dspy-rs` must accept an explicit **Context object** (thread context + resource context + global context) that can be produced by Prometheus’s memory layer.

### 3) Platform topology: Gateway ↔ Agents ↔ Compilers ↔ MCP ↔ Sandbox
Prometheus’s architecture includes a gateway and agent layer, “Framework Compilers”, an MCP server infrastructure (Git MCP, Supabase MCP, AT Protocol MCP), a Microsandbox layer, and external distributed nodes (LLM Supabase Gateway). [3]

**Design implication:**
- `dspy-rs` must treat **tools** and **retrievers** as interfaces that can be backed by MCP servers.
- Execution should be sandbox-friendly: deterministic serialization, explicit resource limits, and cancellation.

### 4) Web runtime caching
The artifact system includes a multi-layer cache (memory + IndexedDB) pattern. [4]

**Design implication:**
- `dspy-rs` should define cache traits (prompt cache, embedding cache, tool-result cache) that can map onto memory/IDB/Redis/Supabase.

## Target runtimes

### Tier 1 (must work early)
- Native Rust (CLI + library)
- Server Rust (Axum / worker process)
- Tauri desktop integration

### Tier 2
- WASM (if we can keep dependencies compatible; LLM calls and tools become host-provided)

### Tier 3
- Embedded / constrained (no-std unlikely for full DSPy; but we can support a “minimal inference harness”)

## High-level crate architecture

Proposed crates:

- `dspy-core`:
  - signatures, fields, examples
  - modules/program execution graph
  - adapters (prompt building, parsing)
  - metrics + evaluation runner
  - optimizers/teleprompters interface
  - event stream types

- `dspy-lm`:
  - LM provider traits
  - provider implementations (OpenAI-compatible, Ollama, etc.)

- `dspy-tools`:
  - tool trait + adapters for Prometheus tool protocol

- `dspy-prometheus`:
  - glue crate: maps Prometheus events/tool calls/memory contexts into `dspy-*` traits

- `dspy-cli`:
  - smoke tests, local runs, fixture execution

## Execution/event model (Prometheus aligned)

Prometheus expects progressive updates while tools run. [2]

We will define:

- `DspyEvent::RunStarted { run_id, program }`
- `DspyEvent::ModuleStarted { path, signature }`
- `DspyEvent::LmCallStarted { provider, model, prompt_hash }`
- `DspyEvent::LmTokenDelta { text }` (optional)
- `DspyEvent::ToolCallStarted { tool_name, args }`
- `DspyEvent::ToolCallDelta { progress }`
- `DspyEvent::ToolCallFinished { ok, output_ref }`
- `DspyEvent::ModuleFinished { outputs, metrics }`
- `DspyEvent::RunFinished { score, artifacts }`

The Prometheus adapter will translate these to the “reasoning-start/delta/end” pattern. [2]

## Checkpoints (acceptance)

1. A minimal `Predict` module can run in a CLI and emit streaming events. [2]
2. Same program can be invoked from a Tauri command and still stream progress events. [1][2]
3. Tool calls can be routed through a Prometheus MCP tool adapter (stub first). [3]

