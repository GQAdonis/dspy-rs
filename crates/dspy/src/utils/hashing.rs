use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

/// calculate a hash for any hashable type
pub fn calculate_hash<T: Hash>(t: &T) -> u64 {
    let mut s = DefaultHasher::new();
    t.hash(&mut s);
    s.finish()
}

/// Helper to hash a string to hex (useful for cache filenames or keys)
pub fn hash_str(s: &str) -> String {
    let h = calculate_hash(&s);
    format!("{:x}", h)
}
