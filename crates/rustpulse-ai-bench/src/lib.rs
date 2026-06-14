//! # rustpulse-ai-bench
//!
//! A scaffold for benchmarking how well AI models generate, fix, and reason
//! about Rust code. **The leaderboard is mocked** — no real LLM calls are
//! made in the MVP. The structure (providers, tasks, runner, scoring) is
//! real so live benchmarking can be added incrementally.
//!
//! The intended live flow (see [`runner`]):
//! 1. Ask a model to generate code for a task.
//! 2. Write it into a temporary Cargo project.
//! 3. Run `cargo check` and `cargo test`.
//! 4. Detect hallucinated crates against crates.io data.
//! 5. Score the model with [`scoring::score`].

pub mod providers;
pub mod runner;
pub mod scoring;
pub mod tasks;

use chrono::{Duration, Utc};
use rustpulse_core::db::Db;
use rustpulse_core::dto::AI_BENCHMARK_CATEGORIES;
use rustpulse_core::Result;

/// Name of the placeholder benchmark.
pub const BENCHMARK_NAME: &str = "rust-bench-mvp";

/// A mocked leaderboard entry. **Illustrative sample data — not the result
/// of a real benchmark run.** The UI labels it as such.
#[derive(Debug, Clone, Copy)]
pub struct MockModel {
    pub model: &'static str,
    pub provider: &'static str,
    pub compile_success_rate: f64,
    pub test_pass_rate: f64,
    pub hallucinated_crate_rate: f64,
    pub unsafe_usage_rate: f64,
    pub cost_usd: f64,
    pub avg_latency_ms: i64,
}

/// The mocked models shown on the placeholder leaderboard.
pub fn sample_models() -> Vec<MockModel> {
    vec![
        MockModel { model: "Claude Opus 4.8", provider: "Anthropic", compile_success_rate: 0.94, test_pass_rate: 0.86, hallucinated_crate_rate: 0.05, unsafe_usage_rate: 0.08, cost_usd: 3.80, avg_latency_ms: 4900 },
        MockModel { model: "GPT-5", provider: "OpenAI", compile_success_rate: 0.92, test_pass_rate: 0.83, hallucinated_crate_rate: 0.07, unsafe_usage_rate: 0.10, cost_usd: 3.40, avg_latency_ms: 5200 },
        MockModel { model: "Gemini 2.5 Pro", provider: "Google", compile_success_rate: 0.90, test_pass_rate: 0.80, hallucinated_crate_rate: 0.09, unsafe_usage_rate: 0.11, cost_usd: 2.10, avg_latency_ms: 4300 },
        MockModel { model: "Llama 4 70B", provider: "Meta", compile_success_rate: 0.81, test_pass_rate: 0.68, hallucinated_crate_rate: 0.16, unsafe_usage_rate: 0.14, cost_usd: 0.30, avg_latency_ms: 3800 },
    ]
}

/// Seed the mocked benchmark runs and their per-task results. Idempotent:
/// runs upsert on `(model, benchmark_name)` and their results are replaced.
pub async fn seed(db: &Db) -> Result<()> {
    let now = Utc::now();
    let started = now - Duration::hours(6);
    let n = AI_BENCHMARK_CATEGORIES.len();

    for m in sample_models() {
        let run_id: i64 = sqlx::query_scalar(
            "INSERT INTO ai_benchmark_runs
               (model, provider, benchmark_name, started_at, completed_at, total_tasks,
                compile_success_rate, test_pass_rate, hallucinated_crate_rate, cost_usd)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
             ON CONFLICT (model, benchmark_name) DO UPDATE SET
               provider = EXCLUDED.provider,
               started_at = EXCLUDED.started_at,
               completed_at = EXCLUDED.completed_at,
               total_tasks = EXCLUDED.total_tasks,
               compile_success_rate = EXCLUDED.compile_success_rate,
               test_pass_rate = EXCLUDED.test_pass_rate,
               hallucinated_crate_rate = EXCLUDED.hallucinated_crate_rate,
               cost_usd = EXCLUDED.cost_usd
             RETURNING id",
        )
        .bind(m.model)
        .bind(m.provider)
        .bind(BENCHMARK_NAME)
        .bind(started)
        .bind(now)
        .bind(n as i32)
        .bind(m.compile_success_rate)
        .bind(m.test_pass_rate)
        .bind(m.hallucinated_crate_rate)
        .bind(m.cost_usd)
        .fetch_one(db)
        .await?;

        // Replace this run's per-task results so re-seeding stays idempotent.
        sqlx::query("DELETE FROM ai_benchmark_results WHERE run_id = $1")
            .bind(run_id)
            .execute(db)
            .await?;

        let nf = n as f64;
        for (i, category) in AI_BENCHMARK_CATEGORIES.iter().enumerate() {
            let idx = i as f64;
            let passed_compile = idx < (m.compile_success_rate * nf).round();
            let passed_tests = idx < (m.test_pass_rate * nf).round();
            let hallucinated: i32 =
                if idx >= nf - (m.hallucinated_crate_rate * nf).round() { 1 } else { 0 };
            let used_unsafe = idx < (m.unsafe_usage_rate * nf).round();
            let latency_ms = m.avg_latency_ms + (i as i64 - (n as i64 / 2)) * 120;

            sqlx::query(
                "INSERT INTO ai_benchmark_results
                   (run_id, task_name, task_category, passed_compile, passed_tests,
                    hallucinated_crates, used_unsafe, latency_ms, tokens_input, tokens_output)
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)",
            )
            .bind(run_id)
            .bind(*category)
            .bind(*category)
            .bind(passed_compile)
            .bind(passed_tests)
            .bind(hallucinated)
            .bind(used_unsafe)
            .bind(latency_ms)
            .bind(1200 + (i as i64) * 60)
            .bind(800 + (i as i64) * 45)
            .execute(db)
            .await?;
        }
    }

    sqlx::query(
        "INSERT INTO data_sources (name, url, description, last_updated_at)
         VALUES ($1,$2,$3, now())
         ON CONFLICT (name) DO UPDATE
           SET url = EXCLUDED.url, description = EXCLUDED.description, last_updated_at = now()",
    )
    .bind("AI Rust Benchmarks")
    .bind("https://github.com/rustpulse/rustpulse")
    .bind("Mocked AI code-generation benchmark for Rust (placeholder).")
    .execute(db)
    .await?;

    tracing::info!("seeded mocked AI benchmark leaderboard");
    Ok(())
}
