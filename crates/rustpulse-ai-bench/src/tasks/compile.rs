//! Does generated code compile? (`cargo check`)

use rustpulse_core::Result;

/// Whether `code` compiles.
///
/// TODO(live): write `code` into a temporary Cargo project (with the declared
/// dependencies), run `cargo check --message-format=json`, and return whether
/// it succeeded along with the diagnostics. Returns `false` until implemented.
pub fn check_compiles(_code: &str) -> Result<bool> {
    Ok(false)
}
