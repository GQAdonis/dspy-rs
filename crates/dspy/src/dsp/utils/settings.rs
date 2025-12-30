use crate::models::LanguageModel;
use crate::retrievers::Retriever;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Clone, Default)]
pub struct Settings {
    pub config: Arc<RwLock<HashMap<String, String>>>,
    pub lm: Arc<RwLock<Option<Arc<dyn LanguageModel>>>>,
    pub rm: Arc<RwLock<Option<Arc<dyn Retriever>>>>,
}

impl Settings {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn configure(
        &self,
        kwargs: HashMap<String, String>,
        lm: Option<Arc<dyn LanguageModel>>,
        rm: Option<Arc<dyn Retriever>>,
    ) {
        {
            let mut config = self.config.write().unwrap();
            for (k, v) in kwargs {
                config.insert(k, v);
            }
        }
        if let Some(lm) = lm {
            *self.lm.write().unwrap() = Some(lm);
        }
        if let Some(rm) = rm {
            *self.rm.write().unwrap() = Some(rm);
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.config.read().unwrap().get(key).cloned()
    }
}

use std::sync::OnceLock;

static SETTINGS_INSTANCE: OnceLock<Settings> = OnceLock::new();

pub fn settings() -> Settings {
    SETTINGS_INSTANCE.get_or_init(Settings::new).clone()
}

pub fn configure(
    kwargs: Option<HashMap<String, String>>,
    lm: Option<Arc<dyn LanguageModel>>,
    rm: Option<Arc<dyn Retriever>>,
) {
    settings().configure(kwargs.unwrap_or_default(), lm, rm);
}
