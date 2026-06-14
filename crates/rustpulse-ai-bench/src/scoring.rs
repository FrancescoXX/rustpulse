//! Aggregate per-task outcomes into model-level rates and an overall score.
//!
//! This is pure and unit tested — the part of the AI benchmark that does not
//! depend on any model or network.

/// The result of evaluating one generated task.
#[derive(Debug, Clone, Copy, Default)]
pub struct TaskOutcome {
    pub passed_compile: bool,
    pub passed_tests: bool,
    pub hallucinated_crates: u32,
    pub used_unsafe: bool,
}

/// Aggregate rates for a model across many tasks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scorecard {
    pub total_tasks: usize,
    pub compile_success_rate: f64,
    pub test_pass_rate: f64,
    pub hallucinated_crate_rate: f64,
    pub unsafe_usage_rate: f64,
    /// Weighted 0..1 summary: rewards compiling + passing tests, lightly
    /// penalizes hallucinated crates.
    pub overall_score: f64,
}

/// Score a set of task outcomes. An empty set scores all zeros.
pub fn score(outcomes: &[TaskOutcome]) -> Scorecard {
    let n = outcomes.len();
    if n == 0 {
        return Scorecard {
            total_tasks: 0,
            compile_success_rate: 0.0,
            test_pass_rate: 0.0,
            hallucinated_crate_rate: 0.0,
            unsafe_usage_rate: 0.0,
            overall_score: 0.0,
        };
    }
    let nf = n as f64;
    let frac = |count: usize| count as f64 / nf;

    let compile = frac(outcomes.iter().filter(|o| o.passed_compile).count());
    let tests = frac(outcomes.iter().filter(|o| o.passed_tests).count());
    let hallucinated = frac(outcomes.iter().filter(|o| o.hallucinated_crates > 0).count());
    let unsafe_rate = frac(outcomes.iter().filter(|o| o.used_unsafe).count());

    let overall = (0.4 * compile + 0.5 * tests - 0.1 * hallucinated).clamp(0.0, 1.0);

    Scorecard {
        total_tasks: n,
        compile_success_rate: compile,
        test_pass_rate: tests,
        hallucinated_crate_rate: hallucinated,
        unsafe_usage_rate: unsafe_rate,
        overall_score: overall,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outcome(compile: bool, tests: bool, hallucinated: u32, used_unsafe: bool) -> TaskOutcome {
        TaskOutcome { passed_compile: compile, passed_tests: tests, hallucinated_crates: hallucinated, used_unsafe }
    }

    #[test]
    fn empty_scores_zero() {
        let s = score(&[]);
        assert_eq!(s.total_tasks, 0);
        assert_eq!(s.overall_score, 0.0);
    }

    #[test]
    fn all_pass_scores_high() {
        let s = score(&[outcome(true, true, 0, false), outcome(true, true, 0, false)]);
        assert!((s.compile_success_rate - 1.0).abs() < 1e-9);
        assert!((s.test_pass_rate - 1.0).abs() < 1e-9);
        // 0.4 * 1 + 0.5 * 1 - 0.1 * 0 == 0.9
        assert!((s.overall_score - 0.9).abs() < 1e-9);
    }

    #[test]
    fn hallucination_lowers_the_score() {
        let clean = score(&[outcome(true, true, 0, false)]);
        let dirty = score(&[outcome(true, true, 2, false)]);
        assert!(dirty.overall_score < clean.overall_score);
        assert!((dirty.hallucinated_crate_rate - 1.0).abs() < 1e-9);
    }

    #[test]
    fn rates_are_fractions() {
        let s = score(&[outcome(true, false, 0, true), outcome(false, false, 1, false)]);
        assert!((s.compile_success_rate - 0.5).abs() < 1e-9);
        assert!((s.unsafe_usage_rate - 0.5).abs() < 1e-9);
        assert!((s.test_pass_rate - 0.0).abs() < 1e-9);
    }
}
