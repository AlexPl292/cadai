//! Paired cadai vs build123d comparison over the published bench results (`bench/results/`).

use std::path::Path;

use serde_json::Value;

/// Reads every `<stamp>.json` and `modelmania-<stamp>.json` in `dir` and returns the report
/// as JSON (`advantage.json`) and Markdown (`advantage.md`).
pub fn report(dir: &Path) -> Result<(Value, String), String> {
    let _ = dir;
    todo!()
}

/// Writes `advantage.json` and `advantage.md` into `dir`.
pub fn write(dir: &Path) -> Result<(), String> {
    let _ = dir;
    todo!()
}
