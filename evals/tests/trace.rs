//! T148: per-session tool call traces of bench sessions and their per-backend sums.
//!
//! The fixtures are the recorded event shapes described in `tool_calls.rs`. Expected sizes are
//! char counts of the fixture strings (counted with `printf '%s' ... | wc -m`); expected tokens
//! are sums of the fixture usage fields, written next to each value.

use cad_evals::bench::claude_usage;
use cad_evals::trace::{
    claude_trace, codex_thread, codex_trace, command_kind, find_rollout, join_rollout, markdown,
    summary, Call,
};
use cad_evals::usage::codex_usage;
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

/// T153: the rollout of the code-mode fixture session (thread `t2`).
const ROLLOUT: &str = include_str!("fixtures/codex-rollout-t2.jsonl");

/// The rollout with every line that contains `needle` replaced by `with` (`None`: dropped).
fn edited(needle: &str, with: Option<&str>) -> String {
    let lines: Vec<String> = ROLLOUT
        .lines()
        .filter_map(|l| match (l.contains(needle), with) {
            (false, _) => Some(l.to_owned()),
            (true, Some(w)) => Some(l.replace(needle, w)),
            (true, None) => None,
        })
        .collect();
    assert_ne!(
        lines.join("\n"),
        ROLLOUT.trim_end(),
        "{needle} not in the fixture"
    );
    lines.join("\n")
}

#[test]
fn codex_thread_is_the_thread_started_id() {
    assert_eq!(codex_thread(CODEX_CODE_MODE).as_deref(), Some("t2"));
    assert_eq!(codex_thread(CODEX).as_deref(), Some("t1"));
    assert_eq!(codex_thread(r#"{"type":"turn.started"}"#), None);
}

#[test]
fn rollout_fills_codex_tokens() {
    let mut calls = codex_trace(CODEX_CODE_MODE).unwrap();
    join_rollout(CODEX_CODE_MODE, ROLLOUT, &mut calls).unwrap();
    // Distinct token_count totals of the fixture (info null and the repeated 30500 skipped):
    // 15000, 30500, 46200, 62000, 77300, 92677. A call takes the total after the token_count
    // that closes its segment: `cat` (before 15000) → 30500; file change and `cad eval` (before
    // 30500) → 46200; spawn_agent (before 46200) → 62000; `pwd` completes after 62000, so the
    // call closed by 77300 was already sent → 92677. ImageView and SubAgentActivity are no calls.
    let tokens: Vec<Option<u64>> = calls.iter().map(|c| c.input_tokens).collect();
    assert_eq!(
        tokens,
        [
            Some(30500),
            Some(46200),
            Some(46200),
            Some(62000),
            Some(92677)
        ]
    );
    // Complete rollout: the last value is the session input of the exec stream.
    assert_eq!(
        tokens.last().copied().flatten(),
        Some(codex_usage(CODEX_CODE_MODE).unwrap().input)
    );
}

#[test]
fn rollout_call_without_a_later_api_call_has_no_tokens() {
    // Without the last two token_count events, `pwd` has no API call after it.
    let rollout = edited("77300", None);
    let rollout: String = rollout
        .lines()
        .filter(|l| !l.contains("92677"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut calls = codex_trace(CODEX_CODE_MODE).unwrap();
    join_rollout(CODEX_CODE_MODE, &rollout, &mut calls).unwrap();
    let tokens: Vec<Option<u64>> = calls.iter().map(|c| c.input_tokens).collect();
    assert_eq!(
        tokens,
        [Some(30500), Some(46200), Some(46200), Some(62000), None]
    );
}

#[test]
fn rollout_that_does_not_match_leaves_tokens_null() {
    for (rollout, words) in [
        // One call fewer than the five completed calls of the exec stream.
        (
            edited("CollabAgentToolCall", None),
            ["4 calls in the rollout", "5 completed calls"],
        ),
        // Same count, but the second call is a command in the rollout and a file change in the
        // exec stream.
        (
            edited(r#""FileChange""#, Some(r#""CommandExecution""#)),
            ["call 2", "file_change"],
        ),
    ] {
        let mut calls = codex_trace(CODEX_CODE_MODE).unwrap();
        let error = join_rollout(CODEX_CODE_MODE, &rollout, &mut calls).unwrap_err();
        for word in words {
            assert!(error.contains(word), "{word}: {error}");
        }
        assert!(calls.iter().all(|c| c.input_tokens.is_none()), "{calls:?}");
    }
    let mut calls = codex_trace(CODEX_CODE_MODE).unwrap();
    let error = join_rollout(CODEX_CODE_MODE, "not json", &mut calls).unwrap_err();
    assert!(error.contains("line 1"), "{error}");
}

#[test]
fn rollout_is_found_by_thread_under_codex_home() {
    let home = std::env::temp_dir().join(format!("cadai-codex-home-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let day = home.join("sessions/2026/12/19");
    std::fs::create_dir_all(&day).unwrap();
    let path = day.join("rollout-2026-12-19T10-00-00-t2.jsonl");
    std::fs::write(&path, ROLLOUT).unwrap();
    // Another thread whose id ends with the same chars.
    std::fs::write(day.join("rollout-2026-12-19T09-00-00-xt2.jsonl"), "").unwrap();
    std::fs::create_dir_all(home.join("sessions/2026/12/18")).unwrap();
    let found = find_rollout(&home, "t2");
    let missing = find_rollout(&home, "t9");
    let no_sessions = find_rollout(&home.join("nothing"), "t2");
    let _ = std::fs::remove_dir_all(&home);
    assert_eq!(found.unwrap(), path);
    for error in [missing.unwrap_err(), no_sessions.unwrap_err()] {
        assert!(error.contains("no rollout"), "{error}");
        // The published error names no host path.
        assert!(!error.contains(home.to_str().unwrap()), "{error}");
    }
}

#[test]
fn rollout_tokens_go_to_the_traced_calls_despite_other_item_events() {
    // Review: an `item.updated` event of `pwd` comes before `ls` starts. The trace lists
    // `ls` first (it counts only started/completed events), and the tokens must follow it.
    let events = [
        r#"{"type":"thread.started","thread_id":"t5"}"#,
        r#"{"type":"turn.started"}"#,
        r#"{"type":"item.updated","item":{"id":"item_1","type":"command_execution","command":"pwd","aggregated_output":"","status":"in_progress"}}"#,
        r#"{"type":"item.started","item":{"id":"item_2","type":"command_execution","command":"ls","aggregated_output":"","status":"in_progress"}}"#,
        r#"{"type":"item.completed","item":{"id":"item_2","type":"command_execution","command":"ls","aggregated_output":"a","status":"completed"}}"#,
        r#"{"type":"item.started","item":{"id":"item_1","type":"command_execution","command":"pwd","aggregated_output":"","status":"in_progress"}}"#,
        r#"{"type":"item.completed","item":{"id":"item_1","type":"command_execution","command":"pwd","aggregated_output":"/w","status":"completed"}}"#,
        r#"{"type":"turn.completed","usage":{"input_tokens":30,"output_tokens":5}}"#,
    ]
    .join("\n");
    let item = r#"{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"CommandExecution"}}}"#;
    let total = |t: u64| {
        format!(
            r#"{{"type":"event_msg","payload":{{"type":"token_count","info":{{"total_token_usage":{{"input_tokens":{t}}}}}}}}}"#
        )
    };
    // Totals 10, 20, 30: `ls` (before 10) → 20, `pwd` (before 20) → 30.
    let rollout = [
        item.to_owned(),
        total(10),
        item.to_owned(),
        total(20),
        total(30),
    ]
    .join("\n");
    let mut calls = codex_trace(&events).unwrap();
    join_rollout(&events, &rollout, &mut calls).unwrap();
    assert_eq!(
        calls,
        [call("ls", 2, 1, Some(20)), call("pwd", 3, 2, Some(30))]
    );
}
