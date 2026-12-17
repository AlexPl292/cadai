//! Thin surfaces over a cadai session: the `cad` command line and the stdio MCP server.

pub mod mcp;

/// Runs the `cad` command line with `args` (without the program name). Returns the exit code.
pub fn run(args: &[String]) -> i32 {
    let _ = args;
    todo!("T025: cad command line")
}
