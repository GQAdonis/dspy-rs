//! Public, ergonomic API for DSPy-like programming in Rust.

pub mod adapters;
pub mod assertions;
pub mod datasets;
pub mod dsp;
pub mod embeddings;
pub mod error;
pub mod evaluations;
pub mod mcp;
pub mod models;
pub mod modules;
pub mod optimizers;
pub mod pmpo;
pub mod primitives;
pub mod propose;
pub mod retrievers;
pub mod server;
pub mod signatures;
pub mod tools;
pub mod utils;

pub use adapters::{Adapter, ChatAdapter, JsonAdapter};
pub use assertions::{Assert, AssertionFn};
pub use error::{DspyError, Result};
pub use evaluations::{Dataset, Evaluate, Metric};
pub use models::{LanguageModel, ModelRequest, ModelResponse, OpenAIModel, Provider};
pub use modules::{ChainOfThought, Module, Predict, ReAct, Retrieve, TypedPredict};
pub use optimizers::BootstrapFewShot;
pub use primitives::{Example, Prediction, Record, Value};
pub use signatures::{Signature, TypedSignature};
pub use tools::{Tool, ToolRuntime};
