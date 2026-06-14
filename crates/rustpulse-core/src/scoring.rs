//! Deterministic trending score for crates.
//!
//! The goal is a simple, explainable ranking — not a black box. We compare a
//! crate's recent 7-day downloads against the previous 7-day window, and
//! deliberately exclude tiny crates so a jump from 5 to 50 downloads cannot
//! dominate the list.

/// A crate must have at least this many downloads in the last 7 days to be
/// eligible for the trending list. Keeps small crates from dominating.
pub const TRENDING_MIN_DOWNLOADS_7D: i64 = 1_000;

/// Growth score = `downloads_7d / max(previous_downloads_7d, 1)`.
///
/// Using `max(.., 1)` avoids division by zero and gives brand-new crates a
/// large-but-finite score.
pub fn trending_score(downloads_7d: i64, previous_downloads_7d: i64) -> f64 {
    let prev = previous_downloads_7d.max(1) as f64;
    downloads_7d as f64 / prev
}

/// Fractional growth between two 7-day windows, e.g. `0.5` == +50%.
/// Useful for display alongside the raw score.
pub fn growth_rate(downloads_7d: i64, previous_downloads_7d: i64) -> f64 {
    let prev = previous_downloads_7d.max(1) as f64;
    (downloads_7d as f64 - prev) / prev
}

/// Whether a crate clears the minimum-downloads bar for trending.
pub fn is_trending_eligible(downloads_7d: i64) -> bool {
    downloads_7d >= TRENDING_MIN_DOWNLOADS_7D
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_doubles_when_downloads_double() {
        assert_eq!(trending_score(2_000, 1_000), 2.0);
    }

    #[test]
    fn score_handles_zero_previous_without_panicking() {
        assert_eq!(trending_score(500, 0), 500.0);
    }

    #[test]
    fn eligibility_uses_an_inclusive_threshold() {
        assert!(!is_trending_eligible(999));
        assert!(is_trending_eligible(1_000));
        assert!(is_trending_eligible(50_000));
    }

    #[test]
    fn growth_rate_is_fractional() {
        assert!((growth_rate(1_500, 1_000) - 0.5).abs() < 1e-9);
        assert!((growth_rate(1_000, 1_000) - 0.0).abs() < 1e-9);
    }
}
