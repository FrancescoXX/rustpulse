//! Benchmark task definitions and per-task evaluators.
//!
//! Each [`TaskCategory`] maps to one of the categories shown on the `/ai`
//! page. The evaluators live in the submodules and are stubs for now.

pub mod compile;
pub mod hallucinated_crates;
pub mod tests;

/// The categories of task the benchmark will eventually cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskCategory {
    GenerateFunction,
    FixCompilerError,
    PassCargoTest,
    AvoidHallucinatedCrates,
    ExplainBorrowChecker,
    RefactorSyncToAsync,
    UseCratesCorrectly,
    RagVsNoRag,
}

impl TaskCategory {
    /// Human-readable label (matches the UI copy).
    pub fn label(self) -> &'static str {
        match self {
            TaskCategory::GenerateFunction => "Generate Rust function from prompt",
            TaskCategory::FixCompilerError => "Fix compiler error",
            TaskCategory::PassCargoTest => "Pass cargo test",
            TaskCategory::AvoidHallucinatedCrates => "Avoid hallucinated crates",
            TaskCategory::ExplainBorrowChecker => "Explain borrow checker issue",
            TaskCategory::RefactorSyncToAsync => "Refactor sync code to async",
            TaskCategory::UseCratesCorrectly => "Use crates correctly",
            TaskCategory::RagVsNoRag => "RAG with docs vs no RAG",
        }
    }
}

/// A single benchmark task: a prompt to give the model, in a category.
#[derive(Debug, Clone)]
pub struct BenchmarkTask {
    pub name: String,
    pub category: TaskCategory,
    pub prompt: String,
}
