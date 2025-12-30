# Prometheus Meta‑Prompting Orchestration (PMPO)

> **Corrected and aligned specification**
>
> This document supersedes earlier drafts and corrects conceptual drift by realigning PMPO with its original whitepapers, technical specifications, and subsequent architectural evolution of the **Universal Agent Runtime**, **A2UI / AG‑UI**, and **Agent‑to‑Agent (A2A)** execution.

------

## 1. What PMPO *Is* (and Is Not)

**PMPO (Prometheus Meta‑Prompting Orchestration)** is a **meta‑prompting control system**, not an agent framework.

PMPO does **not**:

- Own tools
- Execute tasks directly
- Render UI
- Represent long‑lived agents

PMPO **does**:

- Construct, sequence, and govern prompts
- Control reasoning structure via templates
- Produce deterministic intermediate artifacts
- Orchestrate *how* downstream agents think and act

PMPO is best understood as a **prompt compiler + orchestration control plane** embedded into the Prometheus platform.

------

## 2. The Original 7 PMPO Phases (Authoritative)

The original PMPO design defines **seven orchestration phases**.

> **Critical correction**: these are *not* linear steps. Each phase internally executes a full **Spec → Plan → Execute → Reflect (SPER)** loop, producing outputs that feed forward into later phases.

### The 7 Phases

1. **Intent Normalization**
2. **Context & Knowledge Assembly**
3. **Domain Specification**
4. **Strategic Decomposition**
5. **Operational Orchestration**
6. **Evaluation & Arbitration**
7. **Presentation, Memory & Human Control**

Each phase answers a different *class* of question, while using the **same internal cognitive machinery**.

------

## 3. The Recursive SPER Loop (Core Principle)

Every PMPO phase executes the same internal loop:

```mermaid
flowchart LR
    S[Spec] --> P[Plan]
    P --> E[Execute]
    E --> R[Reflect]
    R -->|Refine| S
    R -->|Emit Artifact| O[Phase Output]
```

**Key insight**: PMPO is powerful because *structure is reused*, while **outputs differ by phase**.

------

## 4. Phase‑by‑Phase Breakdown (Corrected)

### Phase 1 — Intent Normalization

**Question:** *What kind of problem is this?*

**SPER Output**:

- Intent classification
- Execution mode (explore / design / execute / research / HITL)
- Confidence & ambiguity scores

This phase stabilizes meaning and prevents downstream over‑ or under‑planning.

------

### Phase 2 — Context & Knowledge Assembly

**Question:** *What do we already know that must influence this run?*

**SPER Output**:

- Ranked memory selections (GraphRAG, artifacts, prior decisions)
- Constraints & invariants
- Relevant templates

This phase ensures reasoning is *anchored*, not generative.

------

### Phase 3 — Domain Specification

**Question:** *What world does this problem live in?*

**SPER Output**:

- Formal specification
- Actors, objects, processes, constraints
- Acceptance criteria

This is the **irreversibility boundary**: after this point, PMPO operates on structured reality, not prose.

------

### Phase 4 — Strategic Decomposition

**Question:** *What must be done, and in what dependency order?*

**SPER Output**:

- Task DAG
- Dependency graph
- Capability requirements

This phase is where PMPO becomes a *systems planner*, not a chat assistant.

------

### Phase 5 — Operational Orchestration

**Question:** *How will execution actually occur?*

**SPER Output**:

- Agent assignments
- Tool bindings
- Execution artifacts (PAS‑X)

This phase bridges PMPO into the **Universal Agent Runtime**.

------

### Phase 6 — Evaluation & Arbitration

**Question:** *Is this correct, complete, and acceptable?*

**SPER Output**:

- Quality scores
- Conflict resolution decisions
- Repair instructions (if needed)

This phase may loop backward to *any prior phase*.

------

### Phase 7 — Presentation, Memory & Human Control

**Question:** *What persists, and how do humans interact with it?*

**SPER Output**:

- A2UI / AG‑UI artifacts
- HTMX / Web Component instructions
- Memory write decisions
- HITL checkpoints

This phase makes PMPO outcomes **operational and trustworthy**.

------

## 5. Agents and Phases Are *Not* 1‑to‑1

**Critical correction**: Agents are **cross‑phase consumers**, not phase owners.

Many agents:

- Observe *all* phases
- Accumulate evidence
- Act only after sufficient context exists

This is intentional and foundational.

------

## 6. Corrected Agent Roles (Phase‑Spanning)

### Meta‑Orchestration Agents

- Intent Router
- Template Selector
- Phase Coordinator

These agents influence *every phase*.

------

### Domain & Planning Agents

- Domain Analysis Agent
- Planner / Decomposer
- Policy & Constraint Guard

These agents consume outputs from **Phases 1–3** and act primarily in **Phases 4–6**.

------

### Execution Agents

- Tool / Skill Binding Agent
- Execution Agent (via Universal Runtime)

These agents only activate **after strategic certainty exists**.

------

### Evaluation & Arbitration Agents

- Critic / Evaluator
- Arbitration Agent

These agents aggregate evidence from *multiple phases* before acting.

------

### Presentation & Human Control Agents

- UI Composition Agent (A2UI / AG‑UI)
- HITL Agent
- Memory Consolidation Agent

These agents finalize PMPO outputs for humans and persistence.

------

## 7. PMPO + Universal Agent Runtime (Correct Relationship)

```mermaid
flowchart TB
    U[User / App]
    U --> PMPO[PMPO Meta‑Prompting Control Plane]
    PMPO -->|PAS‑X Artifacts| URT[Universal Agent Runtime]
    URT -->|Tasks| TOOLS[Agents • MCP • LLMs]
    TOOLS -->|Results| URT
    URT --> PMPO
    PMPO --> UI[A2UI / AG‑UI]
```

PMPO **governs cognition**.
The runtime **executes behavior**.

------

## 8. Why This Architecture Is Powerful

PMPO succeeds because:

- Structure is enforced *before* execution
- Reasoning is reusable across domains
- Agents are constrained, not autonomous
- Humans remain in the control loop
- Outputs are auditable and repeatable

This is not prompt engineering.
This is **cognitive systems engineering**.

------

## 9. Canonical PMPO Definition (Final)

> **PMPO is a meta‑prompting orchestration system that repeatedly applies a structured Spec → Plan → Execute → Reflect loop across seven cognitive phases, producing deterministic artifacts that govern downstream agents, tools, and human interfaces.**

------

## 10. Status

- ✅ Corrected to match original whitepapers
- ✅ Aligned with Universal Agent Runtime
- ✅ Compatible with A2UI / AG‑UI
- ✅ Agent roles clarified and de‑coupled from phases

**This document is now a valid reference artifact for code‑generation agents, platform documentation, and architectural decision‑making.**