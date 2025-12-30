use super::hashing::calculate_hash;
use crate::models::{ModelRequest, ModelResponse};
use std::fs::{self, File};
use std::path::PathBuf;

/// Simple disk-based cache for LLM responses
pub struct Cache {
    cache_dir: PathBuf,
    // In-memory index of hashes to avoid hitting disk constantly if we wanted
    // For now, naive file checks
}

impl Cache {
    pub fn new(cache_dir: impl Into<PathBuf>) -> Self {
        let cache_dir = cache_dir.into();
        fs::create_dir_all(&cache_dir).unwrap_or(());
        Self { cache_dir }
    }

    pub fn get(&self, request: &ModelRequest) -> Option<ModelResponse> {
        let hash = calculate_hash(&serde_json::to_string(request).unwrap_or_default());
        let path = self.cache_dir.join(format!("{}.json", hash));

        if path.exists() {
            if let Ok(file) = File::open(path) {
                let reader = std::io::BufReader::new(file);
                if let Ok(response) = serde_json::from_reader(reader) {
                    return Some(response);
                }
            }
        }
        None
    }

    pub fn insert(&self, request: &ModelRequest, response: &ModelResponse) {
        let hash = calculate_hash(&serde_json::to_string(request).unwrap_or_default());
        let path = self.cache_dir.join(format!("{}.json", hash));

        if let Ok(file) = File::create(path) {
            let writer = std::io::BufWriter::new(file);
            let _ = serde_json::to_writer(writer, response);
        }
    }
}
