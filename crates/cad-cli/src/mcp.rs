//! MCP server over stdio: one JSON-RPC 2.0 message per line.

use std::io::{BufRead, Write};

/// Serves MCP requests from `input` until end of input; writes responses to `output`.
pub fn serve(input: impl BufRead, output: impl Write) -> std::io::Result<()> {
    let _ = (input, output);
    todo!("T025: MCP server")
}
