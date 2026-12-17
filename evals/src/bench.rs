//! Live benchmark runner for the outer loop (`scripts/bench.sh`): isolated agent sessions,
//! host-side measurement, scoring and publication.

use std::path::Path;

use serde_json::Value;

use crate::usage::Usage;

/// Measure the `result` of a cadai model file in the JSON shape of `oracle/measure.py`.
pub fn measure_cad(path: &Path) -> Result<Value, String> {
    let _ = path;
    todo!()
}

/// Aggregate usage from one Claude Code `--output-format stream-json` session.
pub fn claude_usage(events: &str) -> Result<Usage, String> {
    let _ = events;
    todo!()
}
