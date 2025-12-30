# dspy-rs Documentation

This directory is the **root documentation directory** for `dspy-rs`.

## Docs in this conversation

- `DSPY_EXTENSIBILITY_RUST_WASI.md` — Defines the Rust-first extensibility model for a DSPy-like runtime using traits + macros, with WASM components (WASI) as the runtime escape hatch.

## Documentation expectations

- Documentation is considered done when it is complete and reviewed as part of the project’s success criteria. [1]
- For public API items, document semantics (the “why/why-not”), plus panics and safety criteria that aren’t obvious from the code. [13][17]
- Use `cargo doc --open` to generate and review docs; doc comments (`///`) are compiled by `rustdoc` and support Markdown. [14]
