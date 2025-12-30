# F2. Tool-driven UI forms & human-in-the-loop data capture (Prometheus)

Prometheus includes tool-driven form requests where an orchestrator can emit a `ui.form.request` event with a schema, the frontend renders a form, the user submits values, and the orchestrator continues tool execution. [5]

## 1. Why this matters for DSPy-RS

DSPy-style optimization and evaluation often need:
- labeled examples
- preference feedback
- correction data
- structured constraints

We will design `dspy-rs` so these inputs can be collected via Prometheus’s form mechanism and stored as training/evaluation datasets.

## 2. Integration behavior (sequence)

We will align with the tool-driven form request sequence:
1. Orchestrator decides it needs missing args / labeled data.
2. Orchestrator emits `ui.form.request` with a schema.
3. Frontend renders the form and user submits.
4. Orchestrator receives filled values and continues. [5]

## 3. API design implications in Rust

- Provide a `HumanInput`/`FormRequest` abstraction that can be exported as JSON schema.
- Ensure evaluation/optimization can be paused/resumed awaiting form completion.

## 4. Acceptance criteria

- A minimal end-to-end demo where a `dspy-rs` program requests labeling data via a form, then runs an optimizer over the newly created trainset.
