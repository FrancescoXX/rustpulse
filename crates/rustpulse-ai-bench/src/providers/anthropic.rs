//! Anthropic provider (stub).

use async_trait::async_trait;
use rustpulse_core::{Error, Result};

use super::{Completion, ModelProvider};

pub struct AnthropicProvider {
    pub model: String,
    pub api_key: Option<String>,
}

impl AnthropicProvider {
    /// Build from `ANTHROPIC_API_KEY` in the environment.
    pub fn from_env(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            api_key: std::env::var("ANTHROPIC_API_KEY").ok(),
        }
    }
}

#[async_trait]
impl ModelProvider for AnthropicProvider {
    fn model(&self) -> &str {
        &self.model
    }

    fn provider(&self) -> &str {
        "Anthropic"
    }

    async fn complete(&self, _prompt: &str) -> Result<Completion> {
        // TODO(live): POST to the Anthropic Messages API with self.api_key,
        // returning the text plus token usage and measured latency.
        Err(Error::Other(
            "Anthropic provider not configured (no live calls in the MVP)".into(),
        ))
    }
}
