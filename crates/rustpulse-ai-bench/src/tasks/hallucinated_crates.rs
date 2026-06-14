//! Detect "hallucinated" crates: dependencies a model invented that do not
//! actually exist on crates.io.

use std::collections::HashSet;

/// Return the dependency names in `deps` that are not present in the set of
/// `known` crate names.
///
/// The `known` set would be built from RustPulse's own crates.io data, so the
/// check stays offline and fast. (For a stricter check, fall back to the
/// crates.io API for names not in the local set.)
pub fn hallucinated<'a>(deps: &'a [String], known: &HashSet<String>) -> Vec<&'a String> {
    deps.iter().filter(|d| !known.contains(d.as_str())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_unknown_crates() {
        let known: HashSet<String> =
            ["serde", "tokio"].iter().map(|s| s.to_string()).collect();
        let deps = vec![
            "serde".to_string(),
            "tokio".to_string(),
            "definitely_not_a_real_crate".to_string(),
        ];
        let flagged = hallucinated(&deps, &known);
        assert_eq!(flagged.len(), 1);
        assert_eq!(flagged[0], "definitely_not_a_real_crate");
    }
}
