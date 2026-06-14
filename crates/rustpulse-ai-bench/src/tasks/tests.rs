//! Does generated code pass its tests? (`cargo test`)

use rustpulse_core::Result;

/// Whether `code` passes `cargo test`.
///
/// TODO(live): write `code` into a temporary Cargo project and run
/// `cargo test`, parsing the summary line for pass/fail counts. Returns
/// `false` until implemented.
pub fn run_tests(_code: &str) -> Result<bool> {
    Ok(false)
}
