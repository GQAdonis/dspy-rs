use serde::{Deserialize, Serialize};

/// Represents a learnable parameter in a DSPy module.
/// In the current version, this is primarily used to tag fields that optimizers should tune,
/// such as `demos` (Examples) or `instructions` (Signature instructions).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Parameter<T> {
    pub value: T,
    pub learnable: bool,
    // Future: gradients, optimizer parameters
}

impl<T> Parameter<T> {
    pub fn new(value: T) -> Self {
        Self {
            value,
            learnable: true,
        }
    }

    pub fn frozen(value: T) -> Self {
        Self {
            value,
            learnable: false,
        }
    }

    pub fn get(&self) -> &T {
        &self.value
    }

    pub fn get_mut(&mut self) -> &mut T {
        &mut self.value
    }

    pub fn set(&mut self, value: T) {
        if self.learnable {
            self.value = value;
        }
    }
}

// Helper to easily wrap values
pub fn param<T>(value: T) -> Parameter<T> {
    Parameter::new(value)
}
