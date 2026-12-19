//! T148: per-session tool call traces of bench sessions and their per-backend sums.
//!
//! The fixtures are the recorded event shapes described in `tool_calls.rs`. Expected sizes are
//! char counts of the fixture strings (counted with `printf '%s' ... | wc -m`); expected tokens
//! are sums of the fixture usage fields, written next to each value.

use cad_evals::bench::claude_usage;
use cad_evals::trace::{claude_trace, codex_trace, command_kind, markdown, summary, Call};
use serde_json::json;

const CLAUDE: &str = include_str!("fixtures/claude-stream.jsonl");
const CODEX: &str = include_str!("fixtures/codex-exec.jsonl");
const CODEX_CODE_MODE: &str = include_str!("fixtures/codex-exec-code-mode.jsonl");

fn call(kind: &str, input_chars: usize, output_chars: usize, input_tokens: Option<u64>) -> Call {
    Call {
        kind: kind.into(),
        input_chars,
        output_chars,
        input_tokens,
    }
}

#[test]
fn command_kinds() {
    let cases = [
        ("cad eval model.cad", "cad eval"),
        ("cad spec box", "cad spec"),
        ("cad skills show cadai-modeling", "cad skills show"),
        ("cad help", "cad help"),
        ("/bin/zsh -lc 'cad eval model.cad'", "cad eval"),
        ("bash -lc \"cat prompt.md\"", "cat"),
        (
            "/bin/zsh -lc 'cd work && cad spec fillet | head -40'",
            "cad spec",
        ),
        (
            "/bin/zsh -lc 'echo '\\''x'\\'' ; cad eval m.cad'",
            "cad eval",
        ),
        ("cd /tmp/job && ls -la", "ls"),
        ("FOO=1 /usr/local/bin/cad eval m.cad", "cad eval"),
        ("bench-python model.py", "bench-python"),
        ("python3 -c 'print(1)'", "python3"),
        ("", ""),
    ];
    for (command, kind) in cases {
        assert_eq!(command_kind(command), kind, "{command:?}");
    }
}

#[test]
fn claude_trace_lists_main_agent_calls_with_sizes_and_tokens() {
    let trace = claude_trace(CLAUDE).unwrap();
    // Cumulative input + cache_creation + cache_read per distinct main-agent message id:
    // msg_1 3+1000+0 = 1003; msg_2 2+200+1000 = 1202 → 2205; msg_3 2+100+1200 = 1302 → 3507;
    // msg_4 1+50+1300 = 1351 → 4858. The subagent message msg_s1 is left out.
    assert_eq!(
        trace,
        [
            // Bash input = the command, "cat prompt.md" (13); output "Build a cube." (13).
            call("cat", 13, 13, Some(2205)),
            // "cad skills show cadai-modeling" (30); output "..." (3).
            call("cad skills show", 30, 3, Some(3507)),
            // Other tools: compact JSON input, {"file_path":"prompt.md"} (25).
            call("Read", 25, 3, Some(3507)),
            // {"prompt":"check the model"} (28); output "fine" (4). The subagent's own
            // `cad eval` call (toolu_s1) is not in the trace.
            call("Agent", 28, 4, Some(4858)),
        ]
    );
    // The last call's tokens are the session's input total of the row.
    assert_eq!(
        trace[3].input_tokens,
        Some(claude_usage(CLAUDE).unwrap().input)
    );
}

#[test]
fn claude_call_without_a_following_api_call_has_no_tokens() {
    let events = [
        r#"{"type":"assistant","message":{"id":"m1","content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"cad eval a.cad"}}],"usage":{"input_tokens":5,"cache_creation_input_tokens":0,"cache_read_input_tokens":0,"output_tokens":1}},"parent_tool_use_id":null}"#,
        r#"{"type":"user","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":[{"type":"text","text":"ok"},{"type":"text","text":"done"}]}]},"parent_tool_use_id":null}"#,
    ]
    .join("\n");
    // Array content: the text blocks "ok" + "done" (6 chars).
    assert_eq!(
        claude_trace(&events).unwrap(),
        [call("cad eval", 14, 6, None)]
    );
}

#[test]
fn codex_trace_lists_direct_tool_items() {
    assert_eq!(
        codex_trace(CODEX).unwrap(),
        [
            // Unwrapped command "cat prompt.md" (13), aggregated_output "Build a cube." (13).
            call("cat", 13, 13, None),
            // A file change carries no content in the stream.
            call("file_change", 0, 0, None),
            // Query "build123d Box align" (19).
            call("web_search", 19, 0, None),
            call("mcp:cad.eval", 0, 0, None),
            // Started, never completed: "cad eval model.cad" (18), no output.
            call("cad eval", 18, 0, None),
        ]
    );
}

#[test]
fn codex_code_mode_traces_actions_not_wrappers() {
    assert_eq!(
        codex_trace(CODEX_CODE_MODE).unwrap(),
        [
            call("cat", 13, 13, None),
            call("file_change", 0, 0, None),
            // "cad eval model.cad" (18), output "ok" (2).
            call("cad eval", 18, 2, None),
            // Prompt null → 0.
            call("collab:spawn_agent", 0, 0, None),
            // "pwd" (3), output "/work" (5).
            call("pwd", 3, 5, None),
        ]
    );
}

#[test]
fn traces_reject_malformed_events() {
    assert!(claude_trace("not json").unwrap_err().contains("line 1"));
    assert!(codex_trace("{}\nnot json").unwrap_err().contains("line 2"));
}

fn c(kind: &str, input: usize, output: usize) -> serde_json::Value {
    json!({"kind": kind, "input_chars": input, "output_chars": output, "input_tokens": null})
}

fn traces() -> Vec<serde_json::Value> {
    vec![
        json!({"sessions": [
            {"suite": "tasks", "unit": "cube", "backend": "cadai", "error": null, "calls": [
                c("cad skills show", 30, 4000), c("cad spec", 12, 800), c("cad eval", 18, 120),
                c("file_change", 0, 0), c("cad eval", 18, 90),
            ]},
            {"suite": "modelmania", "unit": "2099", "backend": "cadai", "error": null, "calls": [
                c("cad help", 8, 1500), c("Read", 25, 600), c("cad eval", 20, 200),
            ]},
        ]}),
        json!({"sessions": [
            {"suite": "tasks", "unit": "cube", "backend": "build123d", "error": null, "calls": [
                c("cat", 13, 13), c("bench-python", 22, 300), c("bench-python", 22, 50),
            ]},
        ]}),
    ]
}

#[test]
fn summary_sums_per_backend() {
    let s = summary(&traces()).unwrap();
    // cadai: docs 4000 + 800 + 1500; other outputs 120 + 0 + 90 + 600 + 200;
    // inputs 30 + 12 + 18 + 0 + 18 + 8 + 25 + 20; evals: three `cad eval`.
    assert_eq!(
        s["cadai"],
        json!({"sessions": 2, "calls": 8, "evals": 3, "doc_chars": 6300,
               "output_chars": 1010, "input_chars": 131})
    );
    // build123d: outputs 13 + 300 + 50; inputs 13 + 22 + 22; evals: two `bench-python`.
    assert_eq!(
        s["build123d"],
        json!({"sessions": 1, "calls": 3, "evals": 2, "doc_chars": 0,
               "output_chars": 363, "input_chars": 57})
    );
    let table = markdown(&s);
    assert!(
        table.contains(
            "| backend | sessions | calls | evals | doc chars | other output chars | input chars |"
        ),
        "{table}"
    );
    assert!(
        table.contains("| cadai | 2 | 8 | 3 | 6300 | 1010 | 131 |"),
        "{table}"
    );
    assert!(
        table.contains("| build123d | 1 | 3 | 2 | 0 | 363 | 57 |"),
        "{table}"
    );
}

#[test]
fn summary_rejects_malformed_traces() {
    let no_backend = json!({"sessions": [{"calls": []}]});
    assert!(summary(&[no_backend]).unwrap_err().contains("backend"));
    let no_kind = json!({"sessions": [{"backend": "cadai", "calls": [{"input_chars": 1}]}]});
    assert!(summary(&[no_kind]).unwrap_err().contains("kind"));
    assert!(summary(&[json!([])]).unwrap_err().contains("sessions"));
}

#[test]
fn cad_kinds_skip_flags_and_hide_unknown_words() {
    // Review: `cad` takes `--timeout <secs>` before the subcommand
    // (crates/cad-cli/src/lib.rs); `--help`/`-h` are `cad help`. Words that are no cad
    // subcommand (eval, export, help, inspect, mcp, skills, spec; skills: list, show) must not
    // reach the published kind.
    let cases = [
        ("cad --timeout 60 eval m.cad", "cad eval"),
        ("cad --help", "cad help"),
        ("cad -h", "cad help"),
        ("cad model.cad", "cad ?"),
        ("cad skills list", "cad skills list"),
        ("cad skills secret-name", "cad skills ?"),
    ];
    for (command, kind) in cases {
        assert_eq!(command_kind(command), kind, "{command:?}");
    }
}

#[test]
fn claude_messages_without_id_each_count() {
    // Review: assistant events without `message.id` are separate API calls; each adds its usage.
    let assistant = |tool: &str, tokens: u64| {
        format!(
            r#"{{"type":"assistant","message":{{"content":[{{"type":"tool_use","id":"{tool}","name":"Read","input":{{}}}}],"usage":{{"input_tokens":{tokens}}}}},"parent_tool_use_id":null}}"#
        )
    };
    let events = [
        assistant("t1", 10),
        assistant("t2", 20),
        assistant("t3", 40),
    ]
    .join("\n");
    let tokens: Vec<Option<u64>> = claude_trace(&events)
        .unwrap()
        .iter()
        .map(|c| c.input_tokens)
        .collect();
    // t1 → through the next call 10 + 20; t2 → 10 + 20 + 40; t3: no call follows.
    assert_eq!(tokens, [Some(30), Some(70), None]);
}

#[test]
fn trace_report_prints_the_table() {
    let dir = std::env::temp_dir().join(format!("cadai-trace-report-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut paths = Vec::new();
    for (i, t) in traces().iter().enumerate() {
        let path = dir.join(format!("trace-{i}.json"));
        std::fs::write(&path, t.to_string()).unwrap();
        paths.push(path);
    }
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trace_report"))
        .args(&paths)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("| cadai | 2 | 8 | 3 | 6300 | 1010 | 131 |"),
        "{text}"
    );
}
