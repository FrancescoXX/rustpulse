//! Google (Gemini) provider (stub).

use async_trait::async_trait;
use rustpulse_core::{Error, Result};

use super::{Completion, ModelProvider};

pub struct GoogleProvider {
    pub model: String,
    pub api_key: Option<String>,
}

impl GoogleProvider {
    /// Build from `GOOGLE_API_KEY` in the environment.
    pub fn from_env(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            api_key: std::env::var("GOOGLE_API_KEY").ok(),
        }
    }
}

#[async_trait]
impl ModelProvider for GoogleProvider {
    fn model(&self) -> &str {
        &self.model
    }

    fn provider(&self) -> &str {
        "Google"
    }

    async fn complete(&self, _prompt: &str) -> Result<Completion> {
        // TODO(live): POST to the Gemini API with self.api_key.
        Err(Error::Other(
            "Google provider not configured (no live calls in the MVP)".into(),
        ))
    }
}
