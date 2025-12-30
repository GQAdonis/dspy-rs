use crate::primitives::Usage;
use std::sync::{Arc, Mutex};

/// Thread-safe usage tracker
#[derive(Debug, Clone, Default)]
pub struct UsageTracker {
    pub prompt_tokens: Arc<Mutex<u32>>,
    pub completion_tokens: Arc<Mutex<u32>>,
    pub total_tokens: Arc<Mutex<u32>>,
    pub requests: Arc<Mutex<u32>>,
    pub cost: Arc<Mutex<f32>>, // Estimated cost in USD
}

impl UsageTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn track(&self, usage: &Usage) {
        let mut pt = self.prompt_tokens.lock().unwrap();
        *pt += usage.prompt_tokens;

        let mut ct = self.completion_tokens.lock().unwrap();
        *ct += usage.completion_tokens;

        let mut tt = self.total_tokens.lock().unwrap();
        *tt += usage.total_tokens;

        let mut r = self.requests.lock().unwrap();
        *r += 1;

        // Cost calculation would need model pricing, skipping for now
    }

    pub fn get_report(&self) -> String {
        let pt = *self.prompt_tokens.lock().unwrap();
        let ct = *self.completion_tokens.lock().unwrap();
        let tt = *self.total_tokens.lock().unwrap();
        let r = *self.requests.lock().unwrap();

        format!(
            "Usage Report:\nRequests: {}\nPrompt Tokens: {}\nCompletion Tokens: {}\nTotal Tokens: {}",
            r, pt, ct, tt
        )
    }
}
