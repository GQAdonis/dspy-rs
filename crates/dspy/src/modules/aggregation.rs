use crate::primitives::Prediction;
use std::collections::HashMap;

/// Aggregation strategy for combining multiple predictions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AggregationStrategy {
    MajorityVote,
    // Future: WeightedVote, consensus, etc.
}

/// Aggregates a list of predictions into a single prediction based on the strategy.
/// Currently supports Majority Vote for the first field in the prediction.
pub fn aggregate(predictions: &[Prediction], strategy: AggregationStrategy) -> Option<Prediction> {
    if predictions.is_empty() {
        return None;
    }

    match strategy {
        AggregationStrategy::MajorityVote => majority_vote(predictions),
    }
}

fn majority_vote(predictions: &[Prediction]) -> Option<Prediction> {
    // We assume the answer is in the last field or a specific "answer" field.
    // For now, let's just vote on the entire record content (exact match of fields).
    // In practice, we usually care about one specific output field.
    // DSPy Python allows specifying the field. Here we'll try to be generic.

    // Simple heuristic: Serialize the whole record to string to use as map key for voting
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut index_map: HashMap<String, usize> = HashMap::new();

    for (i, pred) in predictions.iter().enumerate() {
        // This is expensive but correct for exact match of all fields
        if let Ok(s) = serde_json::to_string(&pred.record.fields) {
            *counts.entry(s.clone()).or_insert(0) += 1;
            index_map.entry(s).or_insert(i);
        }
    }

    // Find max
    let mut max_count = 0;
    let mut best_key = None;

    for (k, v) in counts {
        if v > max_count {
            max_count = v;
            best_key = Some(k);
        }
    }

    if let Some(k) = best_key {
        let idx = index_map[&k];
        Some(predictions[idx].clone())
    } else {
        None
    }
}
