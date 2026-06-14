//! Model provider abstraction.
//!
//! Real network calls are intentionally **not** wired up in the MVP. These
//! traits/structs are the seams for OpenAI, Anthropic, and Google. Each
//! provider reads its API key from the environment and, today, returns a
//! "not configured" error from `complete`.

pub mod anthropic;
pub mod google;
pub mod openai;

use async_trait::async_trait;
use rustpulse_core::Result;

/// A single model completion plus usage/latency metadata.
#[derive(Debug, Clone)]
pub struct Completion {
    pub text: String,
    pub tokens_input: u32,
    pub tokens_output: u32,
    pub latency_ms: u64,
}

/// Something that can produce a completion for a prompt.
#[async_trait]
pub trait ModelProvider: Send + Sync {
    fn model(&self) -> &str;
    fn provider(&self) -> &str;
    async fn complete(&self, prompt: &str) -> Result<Completion>;
}
