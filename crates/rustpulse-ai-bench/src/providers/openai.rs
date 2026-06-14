//! OpenAI provider (stub).

use async_trait::async_trait;
use rustpulse_core::{Error, Result};

use super::{Completion, ModelProvider};

pub struct OpenAiProvider {
    pub model: String,
    pub api_key: Option<String>,
}

impl OpenAiProvider {
    /// Build from `OPENAI_API_KEY` in the environment.
    pub fn from_env(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            api_key: std::env::var("OPENAI_API_KEY").ok(),
        }
    }
}

#[async_trait]
impl ModelProvider for OpenAiProvider {
    fn model(&self) -> &str {
        &self.model
    }

    fn provider(&self) -> &str {
        "OpenAI"
    }

    async fn complete(&self, _prompt: &str) -> Result<Completion> {
        // TODO(live): POST to the OpenAI Responses/Chat API with self.api_key.
        Err(Error::Other(
            "OpenAI provider not configured (no live calls in the MVP)".into(),
        ))
    }
}
