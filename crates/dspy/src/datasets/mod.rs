use crate::error::Result;
use crate::primitives::Example;

pub mod hotpotqa;
pub mod json;

pub trait DatasetLoader {
    fn load(path: &str) -> Result<Vec<Example>>;
}

// Expose implementations
pub use hotpotqa::HotPotQA;
pub use json::JsonDataset;
