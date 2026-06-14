//! Benchmark runner: orchestrates model → evaluate → score.
//!
//! The MVP does not run this against real models. It is the typed seam where
//! live benchmarking will live.

use rustpulse_core::Result;

use crate::providers::ModelProvider;
use crate::scoring::{score, Scorecard, TaskOutcome};
use crate::tasks::BenchmarkTask;

/// Configuration for a benchmark run.
#[derive(Debug, Clone)]
pub struct RunConfig {
    pub benchmark_name: String,
    /// Whether to give the model retrieval-augmented context (docs).
    pub use_rag: bool,
}

/// The output of a benchmark run.
#[derive(Debug, Clone)]
pub struct RunResult {
    pub scorecard: Scorecard,
    pub outcomes: Vec<TaskOutcome>,
}

/// Run a benchmark for one provider across a set of tasks.
///
/// TODO(live): for each task, call `provider.complete(task.prompt)`, write the
/// generated code into a temporary Cargo project, run `cargo check` /
/// `cargo test`, detect hallucinated crates, and build a [`TaskOutcome`].
pub async fn run_benchmark(
    _provider: &dyn ModelProvider,
    _tasks: &[BenchmarkTask],
    _config: &RunConfig,
) -> Result<RunResult> {
    let outcomes: Vec<TaskOutcome> = Vec::new();
    Ok(RunResult {
        scorecard: score(&outcomes),
        outcomes,
    })
}
