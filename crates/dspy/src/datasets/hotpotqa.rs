use super::JsonDataset;
use crate::error::Result;
use crate::primitives::Example;

pub struct HotPotQA;

impl HotPotQA {
    /// Loads HotPotQA dataset from a JSON path.
    /// HotPotQA usually comes as [ { "question": "...", "answer": "...", ... } ]
    /// We can reuse JsonDataset for this if the format aligns.
    pub fn load(path: &str) -> Result<Vec<Example>> {
        let examples = JsonDataset::load(path)?;
        // Optional: Post-processing for HotPotQA specifically if needed
        // e.g. rename "question" -> "input", "answer" -> "output" if needed by signatures?
        // DSPy usually relies on fields matching signature inputs.
        Ok(examples)
    }
}
