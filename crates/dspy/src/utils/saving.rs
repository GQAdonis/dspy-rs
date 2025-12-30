use crate::error::Result;
use crate::modules::Predict;
use std::fs::File;
use std::path::Path;

/// Trait for modules that can save/load their state
pub trait SaveLoad {
    fn save(&self, path: impl AsRef<Path>) -> Result<()>;
    fn load(&mut self, path: impl AsRef<Path>) -> Result<()>;
}

// Implement for Predict since it holds demos
impl SaveLoad for Predict {
    fn save(&self, path: impl AsRef<Path>) -> Result<()> {
        let file = File::create(path)?;
        serde_json::to_writer_pretty(file, &self.demos)
            .map_err(|e| crate::error::DspyError::Io(e.into()))?;
        Ok(())
    }

    fn load(&mut self, path: impl AsRef<Path>) -> Result<()> {
        let file = File::open(path)?;
        self.demos =
            serde_json::from_reader(file).map_err(|e| crate::error::DspyError::Io(e.into()))?;
        Ok(())
    }
}
