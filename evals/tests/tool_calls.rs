//! T147: sessions count the agent's tool calls.
//!
//! The fixtures in `fixtures/` follow the event shapes of recorded sessions:
//! - `claude-stream.jsonl`: Claude Code `-p --output-format stream-json --verbose` (autopilot
//!   logs). One assistant event per content block or message; `parent_tool_use_id` is set on
//!   the messages of a subagent.
//! - `codex-exec.jsonl`: Codex `exec --json` with direct tool items (`command_execution`,
//!   `file_change`, `mcp_tool_call`, `web_search`).
//! - `codex-exec-code-mode.jsonl`: Codex `exec --json` as the bench runs it (recorded autopilot
//!   log): each model call is a `tool_call` item (`exec`); the commands and file changes it
//!   runs are separate items inside it.
//!
//! Expected counts are counted by hand from the fixture lines.

use cad_evals::bench::claude_usage;
use cad_evals::usage::codex_usage;

const CLAUDE: &str = include_str!("fixtures/claude-stream.jsonl");
const CODEX: &str = include_str!("fixtures/codex-exec.jsonl");
const CODEX_CODE_MODE: &str = include_str!("fixtures/codex-exec-code-mode.jsonl");

#[test]
fn claude_counts_main_agent_tool_use_blocks() {
    let u = claude_usage(CLAUDE).unwrap();
    // tool_use toolu_a1 (own event), toolu_a2 + toolu_a3 (one message), toolu_a4 (Agent).
    // toolu_s1 belongs to the subagent (parent_tool_use_id set): not counted, like its tokens,
    // which the `result` usage leaves out too.
    assert_eq!(u.tool_calls, 4);
    // The `result` usage is the main agent's session total (8 + 1350 + 3500), not one turn.
    assert_eq!((u.input, u.output), (4858, 120));
}

#[test]
fn codex_counts_direct_tool_items() {
    let u = codex_usage(CODEX).unwrap();
    // item_1 command, item_3 file change, item_4 web search, item_5 MCP call, item_6 command
    // (started, never completed). Messages, reasoning and the todo list are no tool calls.
    assert_eq!(u.tool_calls, 5);
    assert_eq!((u.turns, u.input, u.output), (2, 11000, 300));
}

#[test]
fn codex_code_mode_counts_model_calls_not_nested_actions() {
    let u = codex_usage(CODEX_CODE_MODE).unwrap();
    // tool_call item_1, item_3, item_8 and collab_tool_call item_6. The commands (item_2, 5, 9)
    // and the file change (item_4) run inside a tool_call; sub_agent_activity is no call.
    assert_eq!(u.tool_calls, 4);
    assert_eq!((u.turns, u.input, u.output), (1, 92677, 393));
}
