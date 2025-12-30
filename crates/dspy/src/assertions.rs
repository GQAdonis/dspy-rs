use crate::error::{DspyError, Result};
use crate::modules::Module;
use crate::primitives::{Example, Prediction};
use async_trait::async_trait;
use std::sync::Arc;

/// A simple assertion function type.
/// Returns Ok(()) if the assertion passes.
/// Returns Err(String) with a feedback message if it fails.
pub type AssertionFn =
    dyn Fn(&Example, &Prediction) -> std::result::Result<(), String> + Send + Sync;

/// A module that wraps another module and enforces an assertion.
/// If the assertion fails, it retries with feedback.
pub struct Assert {
    module: Arc<dyn Module>,
    assertion: Box<AssertionFn>,
    max_backtracks: usize,
}

impl Assert {
    pub fn new(
        module: Arc<dyn Module>,
        assertion: Box<AssertionFn>,
        max_backtracks: usize,
    ) -> Self {
        Self {
            module,
            assertion,
            max_backtracks,
        }
    }
}

#[async_trait]
impl Module for Assert {
    async fn forward(&self, input: &Example) -> Result<Prediction> {
        let mut history = input.clone();

        // Initial attempt
        let mut prediction = self.module.forward(&history).await?;

        for _ in 0..self.max_backtracks {
            match (self.assertion)(&input, &prediction) {
                Ok(()) => return Ok(prediction), // Assertion passed
                Err(feedback) => {
                    // Assertion failed. Add feedback to history and retry.
                    // This is a naive implementation that appends feedback to a "feedback" field
                    // or modifying the input prompt if possible.
                    // For this MVP, we will assume the underlying module (like ChainOfThought or ReAct)
                    // or the Adapter can handle "past_failures" if we structured it that way.
                    // But simpler: just append "Feedback: <msg>" to the last string field of the input?
                    // Or relies on the inner module being able to see the modified input.

                    // Let's create a specialized mechanism:
                    // We really want to pass "past failures" to the inner module.
                    // Standard DSPy adds them as demos or context.
                    // Here, let's append validation error to the input prompt directly for the next turn.

                    // Find a text field to append to
                    if let Some(key) = history.record.fields.keys().next().cloned() {
                        if let Some(val) = history.record.get_mut(&key) {
                            if let crate::primitives::Value::String(s) = val {
                                // Add the bad output and the feedback
                                // "Previous attempt produced: ... \nFeedback: ...\n"
                                // We need the *actual output* from the prediction to show what was wrong.
                                // Let's grab the first output field.
                                let pred_str = prediction
                                    .record
                                    .fields
                                    .values()
                                    .next()
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("unknown");

                                s.push_str(&format!(
                                    "\n\nPREVIOUS ATTEMPT:\n{}\nFEEDBACK: {}\nRetry:",
                                    pred_str, feedback
                                ));
                            }
                        }
                    }

                    // Retry
                    prediction = self.module.forward(&history).await?;
                }
            }
        }

        // Final check
        match (self.assertion)(&input, &prediction) {
            Ok(()) => Ok(prediction),
            Err(msg) => Err(DspyError::ModelCall(format!(
                "Assertion failed after retries: {}",
                msg
            ))),
        }
    }
}
