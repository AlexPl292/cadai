//! Per-session tool call traces of bench sessions (`bench/results/trace-<date>.json`).
//!
//! A trace lists, per tool call of the main agent, its kind, the size in chars of its input and
//! output, and the cumulative input tokens of the API call after it. It holds no command text,
//! prompt or model source.

use serde_json::{json, Value};

/// One tool call of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// `cad eval`, `cad spec`, `cad skills show`, a program name (`cat`, `bench-python`), a tool
    /// name (`Read`, `Agent`), `file_change`, `web_search`, `mcp:<server>.<tool>`,
    /// `collab:<tool>`.
    pub kind: String,
    pub input_chars: usize,
    pub output_chars: usize,
    /// Session input tokens (cumulative, cache reads and writes included) through the first API
    /// call after this call. `None` when the log has no per-call usage (Codex) or no call follows.
    pub input_tokens: Option<u64>,
}

impl Call {
    pub fn to_json(&self) -> Value {
        json!({
            "kind": self.kind,
            "input_chars": self.input_chars,
            "output_chars": self.output_chars,
            "input_tokens": self.input_tokens,
        })
    }
}

/// The kind of a shell command: its program, or `cad <subcommand>` (`cad skills <action>`).
pub fn command_kind(_command: &str) -> String {
    todo!()
}

/// Trace of one Claude Code `--output-format stream-json --verbose` session.
pub fn claude_trace(_events: &str) -> Result<Vec<Call>, String> {
    todo!()
}

/// Trace of one Codex `exec --json` session.
pub fn codex_trace(_events: &str) -> Result<Vec<Call>, String> {
    todo!()
}

/// Per-backend sums over the sessions of trace files (`{"sessions": [...]}` each):
/// `{backend: {sessions, calls, evals, doc_chars, output_chars, input_chars}}`.
pub fn summary(_traces: &[Value]) -> Result<Value, String> {
    todo!()
}

/// The summary as a Markdown table, one row per backend.
pub fn markdown(_summary: &Value) -> String {
    todo!()
}
