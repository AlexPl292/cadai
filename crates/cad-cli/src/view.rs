//! `cad view`: a local browser viewer of a `.cad` file with live reload.

use std::time::Duration;

/// Runs `cad view <file> [options]` until the process is killed.
pub fn run(file: &str, opts: &[&str], limit: Duration) -> Result<(), String> {
    let _ = (file, opts, limit);
    todo!()
}
