# G2. CI Gates (build/test/coverage) and release process

We will automate verification so the port remains correct and shippable.

## 1. Test-first + README-as-contract

A recommended practice is to write a README describing expected behavior and validate it before releases; we will formalize that in CI via automated tests. [18]

## 2. CI pipeline (GitHub Actions)

- `cargo fmt --check`
- `cargo clippy -- -D warnings`
- `cargo test --all-features`
- coverage via `cargo llvm-cov` (threshold gates)

## 3. Release process

- Versioning: semver
- Tag releases and publish crates
- Maintain a changelog

## 4. Safety/perf checks

If/when hot paths appear, identify and benchmark early. [13]
