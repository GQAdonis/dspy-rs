# A1. Upstream Research Summary (DSPy)

This section captures *what DSPy is* and the key behaviors we must preserve in the Rust port.

## 1. DSPy’s core thesis

DSPy treats plain prompts as mixing an interface (what the LM should do) with an implementation (how to tell it). DSPy isolates the interface as **signatures**, so the implementation can be learned or inferred from data in the context of a larger program. (Upstream doc excerpt) [19]

## 2. First-class primitives

### 2.1 Signatures
Signatures define the input/output “shape” of an LM operation (analogous to a typed function boundary). [19]

### 2.2 Modules (generalized prompting strategies)
DSPy provides built-in modules that abstract prompting techniques and are generalized to handle any signature. [19]

Key built-ins we should treat as first-tier parity targets:
1. `Predict`: basic predictor and the core “learning” container for instructions and demonstrations. [19]
2. `ChainOfThought`: encourages step-by-step reasoning before finalizing the signature’s response. [19]
3. `ProgramOfThought`: generates code and uses its execution result to dictate the response. [19]
4. `ReAct`: an agent module that can use tools to implement the signature. [19]

### 2.3 Programs (module composition)
DSPy modules can be composed into bigger modules (programs). [19]

### 2.4 Evaluation & optimization loop
DSPy supports evaluation and optimization (“teleprompting”) workflows such as:
- `Evaluate` for running evaluations over a devset with a metric and concurrency controls. (From upstream docs summary snippet) [19]
- Teleprompters/optimizers like LabeledFewShot and MIPROv2; MIPROv2 jointly optimizes instructions and few-shot demonstrations using Bayesian optimization. [20]

## 3. Implications for the Rust port

1. **We must preserve the separation** between declarative interface (signature) and compiled/learned implementation (instructions/demos/params). [19]
2. **Modules are generic over signatures**, so Rust must model signatures as a runtime/compile-time hybrid that can drive prompt formatting and structured parsing. [19]
3. **Optimizers must be pluggable** and treat a “program” as the unit of optimization. [20]

## 4. Immediate research TODOs

This summary is derived from a single consolidated doc snapshot; before implementation we will also:
- Pull upstream GitHub source for concrete APIs and edge cases.
- Collect canonical examples/tutorials to create behavior “golden tests”.

(These next research steps are part of our assessment/specification workflow.) [2]
