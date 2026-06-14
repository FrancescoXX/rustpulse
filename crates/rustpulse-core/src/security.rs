//! A simple, computed security-risk signal for a crate.
//!
//! This is intentionally coarse. It is a *signal* derived from public data
//! (RustSec advisories, repo archival, release recency), not a security
//! audit.

use serde::Serialize;

/// Coarse risk status shown next to a crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SecurityStatus {
    /// No known advisory, repo active, released recently.
    Ok,
    /// Has at least one open (unpatched) RustSec advisory.
    Advisory,
    /// No advisory, but no release in a long time.
    Stale,
    /// The linked GitHub repository is archived.
    ArchivedRepo,
    /// Not enough public signal to classify.
    Unknown,
}

/// Inputs used to derive [`SecurityStatus`].
#[derive(Debug, Clone)]
pub struct SecurityInputs {
    pub has_open_advisory: bool,
    pub repo_archived: Option<bool>,
    pub days_since_last_release: Option<i64>,
}

/// A crate with no release in this many days is considered "stale".
pub const STALE_DAYS: i64 = 365;

/// Derive a coarse [`SecurityStatus`] from public signals. The order matters:
/// an open advisory outranks archival, which outranks staleness.
pub fn security_status(i: &SecurityInputs) -> SecurityStatus {
    if i.has_open_advisory {
        return SecurityStatus::Advisory;
    }
    if i.repo_archived == Some(true) {
        return SecurityStatus::ArchivedRepo;
    }
    match i.days_since_last_release {
        Some(days) if days > STALE_DAYS => SecurityStatus::Stale,
        Some(_) => SecurityStatus::Ok,
        None => SecurityStatus::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> SecurityInputs {
        SecurityInputs {
            has_open_advisory: false,
            repo_archived: Some(false),
            days_since_last_release: Some(30),
        }
    }

    #[test]
    fn advisory_wins() {
        let mut i = inputs();
        i.has_open_advisory = true;
        i.repo_archived = Some(true);
        assert_eq!(security_status(&i), SecurityStatus::Advisory);
    }

    #[test]
    fn archived_repo_detected() {
        let mut i = inputs();
        i.repo_archived = Some(true);
        assert_eq!(security_status(&i), SecurityStatus::ArchivedRepo);
    }

    #[test]
    fn stale_when_no_recent_release() {
        let mut i = inputs();
        i.days_since_last_release = Some(STALE_DAYS + 1);
        assert_eq!(security_status(&i), SecurityStatus::Stale);
    }

    #[test]
    fn ok_when_healthy() {
        assert_eq!(security_status(&inputs()), SecurityStatus::Ok);
    }

    #[test]
    fn unknown_without_release_info() {
        let mut i = inputs();
        i.days_since_last_release = None;
        assert_eq!(security_status(&i), SecurityStatus::Unknown);
    }
}
