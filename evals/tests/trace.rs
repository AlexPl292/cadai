//! T148: per-session tool call traces of bench sessions and their per-backend sums.
//!
//! The fixtures are the recorded event shapes described in `tool_calls.rs`. Expected sizes are
//! char counts of the fixture strings (counted with `printf '%s' ... | wc -m`); expected tokens
//! are sums of the fixture usage fields, written next to each value.

use cad_evals::bench::claude_usage;
use cad_evals::trace::{
    boolean_causes, cad_diagnostics, claude_trace, codex_thread, codex_trace, command_kind,
    command_programs, diagnostic_markdown, diagnostic_summary, fail_alone_markdown,
    fail_alone_summary, fillet_causes, find_rollout, join_rollout, markdown, profile_causes,
    program_markdown, program_summary, python_diagnostic, summary, template_markdown,
    template_summary, Call, Diagnostic,
};
use cad_evals::usage::codex_usage;
use serde_json::json;

const CLAUDE: &str = include_str!("fixtures/claude-stream.jsonl");
const CODEX: &str = include_str!("fixtures/codex-exec.jsonl");
const CODEX_CODE_MODE: &str = include_str!("fixtures/codex-exec-code-mode.jsonl");

/// A non-shell call: no `programs`.
fn call(kind: &str, input_chars: usize, output_chars: usize, input_tokens: Option<u64>) -> Call {
    Call {
        kind: kind.into(),
        input_chars,
        output_chars,
        input_tokens,
        programs: None,
        failed: None,
        diagnostics: None,
    }
}

/// `c` with `failed` set (T181).
fn failed(c: Call, failed: bool) -> Call {
    Call {
        failed: Some(failed),
        ..c
    }
}

/// `c` with `diagnostics` set to `(level, op)` pairs (T181).
fn diagnosed(c: Call, diagnostics: &[(&str, &str)]) -> Call {
    Call {
        diagnostics: Some(diag(diagnostics)),
        ..c
    }
}

fn diag(pairs: &[(&str, &str)]) -> Vec<Diagnostic> {
    pairs
        .iter()
        .map(|(level, op)| Diagnostic::new(level, op))
        .collect()
}

/// A shell call whose command runs the single program `kind` (T174).
fn shell(kind: &str, input_chars: usize, output_chars: usize, input_tokens: Option<u64>) -> Call {
    Call {
        programs: Some(vec![kind.into()]),
        ..call(kind, input_chars, output_chars, input_tokens)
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
            shell("cat", 13, 13, Some(2205)),
            // "cad skills show cadai-modeling" (30); output "..." (3). T181: a cad call; its
            // output has no cadai message. No `is_error` in the fixture: no `failed`.
            diagnosed(shell("cad skills show", 30, 3, Some(3507)), &[]),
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
        // T181: the result has no `is_error`, so no `failed`; the output has no cadai message.
        [diagnosed(shell("cad eval", 14, 6, None), &[])]
    );
}

#[test]
fn codex_trace_lists_direct_tool_items() {
    assert_eq!(
        codex_trace(CODEX).unwrap(),
        [
            // Unwrapped command "cat prompt.md" (13), aggregated_output "Build a cube." (13).
            // T181: exit code 0.
            failed(shell("cat", 13, 13, None), false),
            // A file change carries no content in the stream.
            call("file_change", 0, 0, None),
            // Query "build123d Box align" (19).
            call("web_search", 19, 0, None),
            call("mcp:cad.eval", 0, 0, None),
            // Started, never completed: "cad eval model.cad" (18), no output, no exit code.
            shell("cad eval", 18, 0, None),
        ]
    );
}

#[test]
fn codex_code_mode_traces_actions_not_wrappers() {
    assert_eq!(
        codex_trace(CODEX_CODE_MODE).unwrap(),
        [
            // T181: every command exits 0.
            failed(shell("cat", 13, 13, None), false),
            call("file_change", 0, 0, None),
            // "cad eval model.cad" (18), output "ok" (2): no cadai message.
            diagnosed(failed(shell("cad eval", 18, 2, None), false), &[]),
            // Prompt null → 0.
            call("collab:spawn_agent", 0, 0, None),
            // "pwd" (3), output "/work" (5).
            failed(shell("pwd", 3, 5, None), false),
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
    // T174: the program table, from traces without `programs` (see
    // `program_summary_reads_traces_without_programs`).
    assert!(
        text.contains(
            "| cadai | 1 | cad eval 3, Read 1, cad help 1, cad skills show 1, cad spec 1, file_change 1 |"
        ),
        "{text}"
    );
    assert!(
        text.contains("| build123d | 1 | bench-python 2, cat 1 |"),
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
        [shell("ls", 2, 1, Some(20)), shell("pwd", 3, 2, Some(30))]
    );
}

/// T174: every simple command of a shell call, in order.
#[test]
fn command_programs_list_every_simple_command() {
    let cases: [(&str, &[&str]); 14] = [
        // A heredoc write, then an eval. The body holds `;`, `&&` and a line that starts with
        // `cad`: none of them adds a program.
        (
            "cat > model.cad <<'EOF'\nresult = box(1, 2, 3); x && y\ncad eval secret.cad\nEOF\ncad eval model.cad",
            &["cat>.cad", "cad eval"],
        ),
        ("pwd && ls -la", &["pwd", "ls"]),
        // Quoted operators do not split.
        ("echo 'a; b' ; ls", &["echo", "ls"]),
        ("echo \"x && y | z\"", &["echo"]),
        // A shell wrapper is unwrapped; `cd` is a program too.
        (
            "/bin/zsh -lc 'cd /tmp/job && cat > model.py <<EOF\nprint(1); a || b\nEOF\nbench-python model.py'",
            &["cd", "cat>.py", "bench-python"],
        ),
        // Pipes split; fd redirects are no writes.
        ("cad eval m.cad 2>&1 | head -40", &["cad eval", "head"]),
        ("ls 2>/dev/null; echo x > /dev/null", &["ls", "echo"]),
        // `<<-` strips leading tabs of the closing line; `>>` appends.
        ("cat >> notes.txt <<-EOF\n\tline; pwd\n\tEOF\npwd", &["cat>.txt", "pwd"]),
        // The redirect may follow the heredoc operator, or touch the word before it.
        ("cat <<EOF > part.step\nx\nEOF", &["cat>.step"]),
        ("echo hi>out.cad", &["echo>.cad"]),
        // No extension, or one that could be a name: only `>` is kept.
        ("cat > Makefile <<EOF\nx\nEOF", &["cat>"]),
        ("echo x > a.secretname", &["echo>"]),
        ("FOO=1 /usr/local/bin/cad --timeout 60 eval m.cad", &["cad eval"]),
        ("", &[]),
    ];
    for (command, programs) in cases {
        assert_eq!(command_programs(command), programs, "{command:?}");
    }
}

#[test]
fn line_continuations_and_comments_add_no_program() {
    // Review: a backslash-newline joins lines; a `#` comment is no command and its text must not
    // reach the published trace. A quoted `#` or one inside a word is no comment.
    let cases: [(&str, &[&str]); 4] = [
        ("cd /job && \\\n  cad eval m.cad", &["cd", "cad eval"]),
        (
            "#Write_the_flange_model\ncat > m.cad <<EOF\nx\nEOF\ncad eval m.cad # check_it",
            &["cat>.cad", "cad eval"],
        ),
        ("echo '#x' a#b; ls", &["echo", "ls"]),
        ("  # only a comment; secret_word", &[]),
    ];
    for (command, programs) in cases {
        assert_eq!(command_programs(command), programs, "{command:?}");
    }
}

#[test]
fn heredoc_does_not_change_the_kind() {
    // The body's `cad spec` line is no command; the kind is the `cad eval` after the body.
    let command = "cat > m.cad <<EOF\ncad spec box\nEOF\ncad eval m.cad";
    assert_eq!(command_kind(command), "cad eval");
    assert_eq!(command_kind("pwd && ls -la"), "pwd");
}

#[test]
fn shell_calls_carry_programs_in_the_trace() {
    let command = "cat > model.cad <<'EOF'\nbox(1, 1, 1)\nEOF\ncad eval model.cad";
    let tool_use = json!({"type": "tool_use", "id": "t1", "name": "Bash",
                          "input": {"command": command}});
    let events = json!({"type": "assistant", "parent_tool_use_id": null,
                        "message": {"id": "m1", "content": [tool_use]}})
    .to_string();
    let trace = claude_trace(&events).unwrap();
    assert_eq!(trace[0].kind, "cad eval");
    let expected = vec!["cat>.cad".to_owned(), "cad eval".to_owned()];
    assert_eq!(trace[0].programs, Some(expected));
    let published = trace[0].to_json();
    assert_eq!(published["programs"], json!(["cat>.cad", "cad eval"]));
    // Codex `exec_command` calls (command_execution items) get the same list.
    let item = json!({"id": "item_1", "type": "command_execution",
                      "command": format!("/bin/zsh -lc {}", shell_quote(command)),
                      "aggregated_output": "ok", "status": "completed"});
    let events = json!({"type": "item.completed", "item": item}).to_string();
    let codex = codex_trace(&events).unwrap();
    assert_eq!(codex[0].programs, trace[0].programs);
    // A non-shell call has no `programs` key.
    let read = call("Read", 1, 1, None).to_json();
    assert!(read.get("programs").is_none(), "{read}");
}

/// `'...'` quoting for a zsh `-c` script.
fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', r"'\''"))
}

fn p(kind: &str, programs: &[&str]) -> serde_json::Value {
    json!({"kind": kind, "input_chars": 1, "output_chars": 1, "input_tokens": null,
           "programs": programs})
}

fn program_traces() -> Vec<serde_json::Value> {
    vec![json!({"sessions": [
        {"suite": "tasks", "unit": "cube", "backend": "cadai", "error": null, "calls": [
            p("pwd", &["pwd"]), p("cad eval", &["cat>.cad", "cad eval"]),
            p("pwd", &["pwd", "ls"]), c("Write", 9, 0), c("Read", 9, 9), c("mcp:cad.eval", 9, 9),
        ]},
        {"suite": "tasks", "unit": "cube", "backend": "build123d", "error": null, "calls": [
            p("cat", &["cat>.py", "bench-python"]), p("ls", &["ls"]), c("file_change", 0, 0),
        ]},
    ]})]
}

#[test]
fn program_summary_counts_programs_and_look_around_calls() {
    let s = program_summary(&program_traces()).unwrap();
    // Look-around: no cad/bench-python run (`cad ...`, `mcp:cad.*`) and no write (`>` kinds,
    // Write/Edit/file_change). cadai: `pwd`, `pwd && ls`, Read → 3; build123d: `ls` → 1.
    assert_eq!(
        s["cadai"],
        json!({"look_around": 3, "programs": {"pwd": 2, "cat>.cad": 1, "cad eval": 1, "ls": 1,
               "Write": 1, "Read": 1, "mcp:cad.eval": 1}})
    );
    assert_eq!(
        s["build123d"],
        json!({"look_around": 1, "programs": {"cat>.py": 1, "bench-python": 1, "ls": 1,
               "file_change": 1}})
    );
    let table = program_markdown(&s);
    assert!(
        table.contains("| backend | look-around calls | programs |"),
        "{table}"
    );
    // Most calls first, ties by name.
    assert!(
        table.contains(
            "| cadai | 3 | pwd 2, Read 1, Write 1, cad eval 1, cat>.cad 1, ls 1, mcp:cad.eval 1 |"
        ),
        "{table}"
    );
    assert!(
        table.contains("| build123d | 1 | bench-python 1, cat>.py 1, file_change 1, ls 1 |"),
        "{table}"
    );
}

#[test]
fn program_summary_reads_traces_without_programs() {
    // Older traces: a call's programs are its kind. cadai: Read is the only look-around call;
    // build123d: `cat`.
    let s = program_summary(&traces()).unwrap();
    assert_eq!(
        s["cadai"],
        json!({"look_around": 1, "programs": {"cad eval": 3, "cad skills show": 1,
               "cad spec": 1, "file_change": 1, "cad help": 1, "Read": 1}})
    );
    assert_eq!(
        s["build123d"],
        json!({"look_around": 1, "programs": {"cat": 1, "bench-python": 2}})
    );
    let bad = json!({"sessions": [{"backend": "cadai", "calls": [{"kind": "ls", "programs": 3}]}]});
    assert!(program_summary(&[bad]).unwrap_err().contains("programs"));
}

// T181: outputs copied from real runs (`target/debug/cad eval <file>` at 91f8eb2; the Python
// tracebacks from `oracle/.venv`, build123d 0.14 / OCP). Claude's Bash result puts
// "Exit code 1" before the output of a failed command.

/// `plate = box(20,3,10)` / `result = plate.edges("|Z").fillet(2)`.
const FILLET_OVERLAP: &str = "Exit code 1\ncad: o.cad: line 2, col 28: `fillet` in `result` failed on 4 edges [line (length 10) at (0, 0, 5), line (length 10) at (0, 3, 5), line (length 10) at (20, 0, 5), line (length 10) at (20, 3, 5)]: each edge works alone, but the edges line (length 10) at (0, 0, 5) and line (length 10) at (0, 3, 5) fail together: they are 3 apart on the face between them, and two rounds need 2 × radius = 4 there, so they overlap. The largest radius that works here: R≈1.4. Hint: Use a radius below 1.5 for these edges, or leave one of them out of the selection (narrow it with `min_x=`... or `created_by=`) and round it alone with a smaller radius, or not at all.";

/// `a = box(10,10,10)` / `c = box(1,1,1).move(50,50,50)` / `result = a - c`.
const REMOVED_NOTHING: &str = "part `result`: valid, 1 solid\nvolume 1000 area 600\nbbox x 0..10 y 0..10 z 0..10\nfaces 6 (plane 6), edges 12\nfeatures: a 6\nwarning: line 3, col 12: `-` (difference) in `result` removed nothing from `a`: the tool `c` (bbox x 50..51, y 50..51, z 50..51) does not overlap it. Hint: Move the tool onto the part (the part's bbox x 0..10, y 0..10, z 0..10): check its `.move(...)` offsets against the sizes. Delete the cut if it is not needed.";

/// `result = box(10,10,10` (missing `)`).
const MISSING_PAREN: &str = "Exit code 1\ncad: s.cad: line 2, col 1: expected `)` to close the arguments of `box(`, found end of file. Hint: Add the missing `)`.";

/// `result = boxx(10,10,10)`.
const UNKNOWN_FUNCTION: &str =
    "Exit code 1\ncad: u.cad: line 1, col 10: unknown function `boxx`. Hint: Did you mean `box`?";

/// `bracketplate = 5` / `result = bracketplate(1)` (hint list cut).
const USER_VARIABLE: &str = "Exit code 1\ncad: x.cad: line 2, col 10: `bracketplate` is a variable, not a function. Hint: Use it without `(...)`, or call one of: box, cylinder, cone, sphere, move.";

/// A failed OCP call. The oracle's OCP raises `OCP.OCP.Standard.Standard_Failure` for
/// `BRepBuilderAPI_MakeEdge(p, p).Edge()`; OCP names a `StdFail_NotDone` the same way, with
/// the module `OCP.OCP.StdFail`.
const NOT_DONE: &str = "Exit code 1\nTraceback (most recent call last):\n  File \"/tmp/job/model.py\", line 6, in <module>\n    m.Shape()\nOCP.OCP.StdFail.StdFail_NotDone: BRep_API: command not done";

/// build123d `fillet(Box(10,10,10).edges(), 20)` (frames and message cut).
const VALUE_ERROR: &str = "Traceback (most recent call last):\n  File \"/tmp/job/model.py\", line 3, in <module>\n    result = fillet(b.edges(), 20)\n             ^^^^^^^^^^^^^^^^^^^^^\n  File \"/x/build123d/topology/three_d.py\", line 450, in fillet\n    raise ValueError(\nValueError: Failed creating a fillet with radius of 20 on 12 of 12 edges (no starting solution: [0] at (-5, -5, 0)), try a smaller value or use max_fillet() to find the largest valid fillet radius";

/// T216: an error of the power operator is counted under `**`, in both spellings. The text is
/// the engine's own error.
#[test]
fn a_power_error_has_the_operation_power() {
    for src in ["x = 2 ** \"a\"\n", "x = 0 ^ -1\n"] {
        let e = match cad_lang::eval(&cad_kernel::OcctKernel, src) {
            Ok(_) => panic!("expected an error for {src:?}"),
            Err(e) => e,
        };
        let line = format!("cad: m.cad: {e}");
        assert_eq!(cad_diagnostics(&line), diag(&[("error", "**")]), "{line}");
    }
}

#[test]
fn cad_messages_give_level_and_operation() {
    // T185: a fillet message carries its cause.
    assert_eq!(
        cad_diagnostics(FILLET_OVERLAP),
        vec![Diagnostic::with_cause(
            "error",
            "fillet",
            "overlapping-rounds"
        )]
    );
    // T200: a boolean message carries its cause.
    assert_eq!(
        cad_diagnostics(REMOVED_NOTHING),
        vec![Diagnostic::with_cause("warning", "-", "removes-nothing")]
    );
    assert_eq!(cad_diagnostics(MISSING_PAREN), diag(&[("error", "syntax")]));
    assert_eq!(
        cad_diagnostics(UNKNOWN_FUNCTION),
        diag(&[("error", "unknown-name")])
    );
    assert_eq!(cad_diagnostics(USER_VARIABLE), diag(&[("error", "other")]));
    // No cadai message: no diagnostics. Several messages: one each, in order.
    assert_eq!(cad_diagnostics("part `result`: valid, 1 solid"), diag(&[]));
    let both = format!(
        "{REMOVED_NOTHING}\n{}",
        &FILLET_OVERLAP["Exit code 1\n".len()..]
    );
    assert_eq!(
        cad_diagnostics(&both),
        vec![
            Diagnostic::with_cause("warning", "-", "removes-nothing"),
            Diagnostic::with_cause("error", "fillet", "overlapping-rounds")
        ]
    );
}

#[test]
fn aliases_on_the_line_after_a_signature_are_built_ins() {
    // Review: `grammar/cad.ebnf` puts `[circular_pattern, polar_pattern]` on the line after
    // the `pattern_circular(...)` signature. The message is the real one of
    // `box(1,1,1).polar_pattern(0)` with the alias in place of the canonical name.
    let out = "cad: p.cad: line 1, col 35: `polar_pattern` count = 0 is not valid; it must be a whole number from 1 to 1000.";
    assert_eq!(cad_diagnostics(out), diag(&[("error", "polar_pattern")]));
    let out = "cad: p.cad: line 1, col 35: `circular_pattern` count = 0 is not valid.";
    assert_eq!(cad_diagnostics(out), diag(&[("error", "circular_pattern")]));
}

#[test]
fn python_failure_gives_the_exception_class() {
    assert_eq!(
        python_diagnostic(NOT_DONE),
        Diagnostic::new("error", "OCP.OCP.StdFail.StdFail_NotDone")
    );
    assert_eq!(
        python_diagnostic(VALUE_ERROR),
        Diagnostic::new("error", "ValueError")
    );
    // A last line whose class does not end in Error/Exception/Failure/NotDone, or no
    // traceback at all: `other`.
    let interrupted =
        "Traceback (most recent call last):\n  File \"m.py\", line 1\nKeyboardInterrupt";
    assert_eq!(
        python_diagnostic(interrupted),
        Diagnostic::new("error", "other")
    );
    assert_eq!(
        python_diagnostic("Exit code 137\nKilled"),
        Diagnostic::new("error", "other")
    );
}

/// A Claude session with one Bash call of `command` whose result is `output`, `is_error` as
/// given (`None`: no key).
fn claude_call(command: &str, output: &str, is_error: Option<bool>) -> String {
    let tool_use = json!({"type": "tool_use", "id": "t1", "name": "Bash",
                          "input": {"command": command}});
    let mut result = json!({"type": "tool_result", "tool_use_id": "t1", "content": output});
    if let Some(is_error) = is_error {
        result["is_error"] = json!(is_error);
    }
    [
        json!({"type": "assistant", "parent_tool_use_id": null,
               "message": {"id": "m1", "content": [tool_use]}}),
        json!({"type": "user", "parent_tool_use_id": null,
               "message": {"content": [result]}}),
    ]
    .map(|e| e.to_string())
    .join("\n")
}

/// A Codex session with one completed command of `command`, `output` and `exit_code`.
fn codex_call(command: &str, output: &str, exit_code: i64) -> String {
    let item = json!({"id": "item_1", "type": "command_execution",
                      "command": format!("/bin/zsh -lc {}", shell_quote(command)),
                      "aggregated_output": output, "exit_code": exit_code,
                      "status": "completed"});
    json!({"type": "item.completed", "item": item}).to_string()
}

#[test]
fn failed_calls_and_diagnostics_reach_the_trace() {
    // Claude: `is_error` gives `failed`; a cad call gets the diagnostics of its output.
    let events = claude_call("cad eval x.cad", USER_VARIABLE, Some(true));
    let trace = claude_trace(&events).unwrap();
    assert_eq!(trace[0].failed, Some(true));
    assert_eq!(trace[0].diagnostics, Some(diag(&[("error", "other")])));
    let published = trace[0].to_json();
    assert_eq!(published["failed"], json!(true));
    assert_eq!(
        published["diagnostics"],
        json!([{"level": "error", "op": "other"}])
    );
    // The user variable and the file name are nowhere in the published call.
    let text = published.to_string();
    for secret in ["bracketplate", "x.cad"] {
        assert!(!text.contains(secret), "{secret}: {text}");
    }
    // A warning on a successful run; `is_error: false` gives `failed: false`.
    let events = claude_call("cad eval m.cad", REMOVED_NOTHING, Some(false));
    let trace = claude_trace(&events).unwrap();
    assert_eq!(trace[0].failed, Some(false));
    assert_eq!(
        trace[0].diagnostics,
        Some(vec![Diagnostic::with_cause(
            "warning",
            "-",
            "removes-nothing"
        )])
    );
    // No `is_error`: no `failed` key.
    let events = claude_call("cad eval m.cad", "ok", None);
    let published = claude_trace(&events).unwrap()[0].to_json();
    assert!(published.get("failed").is_none(), "{published}");
    assert_eq!(published["diagnostics"], json!([]));
    // A cad run inside a longer command line is a cad call too.
    let events = claude_call(
        "cat > m.cad <<'EOF'\nbox(\nEOF\ncad eval m.cad",
        MISSING_PAREN,
        Some(true),
    );
    assert_eq!(
        claude_trace(&events).unwrap()[0].diagnostics,
        Some(diag(&[("error", "syntax")]))
    );
    // Codex: exit code ≠ 0 gives `failed: true`.
    let codex = codex_trace(&codex_call("cad eval u.cad", UNKNOWN_FUNCTION, 1)).unwrap();
    assert_eq!(codex[0].failed, Some(true));
    assert_eq!(
        codex[0].diagnostics,
        Some(diag(&[("error", "unknown-name")]))
    );
    let codex = codex_trace(&codex_call("ls", "m.cad", 0)).unwrap();
    assert_eq!(codex[0].failed, Some(false));
    // Not a cad or build123d call: no diagnostics, even with a `cad:` line in the output.
    assert_eq!(codex[0].diagnostics, None);
    let codex = codex_trace(&codex_call("cat log.txt", FILLET_OVERLAP, 0)).unwrap();
    assert_eq!(codex[0].diagnostics, None);
}

#[test]
fn failed_build123d_call_gets_the_exception_class() {
    let events = claude_call("bench-python model.py", NOT_DONE, Some(true));
    let published = claude_trace(&events).unwrap()[0].to_json();
    assert_eq!(published["failed"], json!(true));
    assert_eq!(
        published["diagnostics"],
        json!([{"level": "error", "op": "OCP.OCP.StdFail.StdFail_NotDone"}])
    );
    assert!(!published.to_string().contains("command not done"));
    let codex = codex_trace(&codex_call("bench-python model.py", VALUE_ERROR, 1)).unwrap();
    assert_eq!(codex[0].diagnostics, Some(diag(&[("error", "ValueError")])));
    // A build123d run that works has no diagnostics.
    let codex = codex_trace(&codex_call("bench-python model.py", "ok", 0)).unwrap();
    assert_eq!(codex[0].diagnostics, None);
    let events = claude_call("bench-python model.py", "ok", Some(false));
    assert!(claude_trace(&events).unwrap()[0]
        .to_json()
        .get("diagnostics")
        .is_none());
}

fn d(kind: &str, failed: bool, diagnostics: serde_json::Value) -> serde_json::Value {
    json!({"kind": kind, "input_chars": 1, "output_chars": 1, "input_tokens": null,
           "programs": [kind], "failed": failed, "diagnostics": diagnostics})
}

fn diagnostic_traces() -> Vec<serde_json::Value> {
    let e = |op: &str| json!({"level": "error", "op": op});
    let w = |op: &str| json!({"level": "warning", "op": op});
    vec![json!({"sessions": [
        {"suite": "tasks", "unit": "cube", "backend": "cadai", "error": null, "calls": [
            d("cad eval", true, json!([e("fillet")])),
            d("cad eval", false, json!([w("-"), w("-")])),
            d("cad eval", true, json!([e("syntax")])),
            d("cad eval", true, json!([e("fillet")])),
            d("cad eval", false, json!([])),
            c("Read", 1, 1),
        ]},
        {"suite": "tasks", "unit": "cube", "backend": "build123d", "error": null, "calls": [
            d("bench-python", true, json!([e("ValueError")])),
            json!({"kind": "ls", "input_chars": 1, "output_chars": 1, "input_tokens": null,
                   "programs": ["ls"], "failed": true}),
        ]},
    ]})]
}

#[test]
fn diagnostic_summary_counts_failed_calls_and_operations() {
    let s = diagnostic_summary(&diagnostic_traces()).unwrap();
    // cadai: 3 failed calls; `warning -` twice in one call counts as one call.
    assert_eq!(
        s["cadai"],
        json!({"failed": 3, "diagnostics": {"error fillet": 2, "warning -": 1, "error syntax": 1}})
    );
    assert_eq!(
        s["build123d"],
        json!({"failed": 2, "diagnostics": {"error ValueError": 1}})
    );
    let table = diagnostic_markdown(&s);
    assert!(
        table.contains("| backend | failed calls | calls per diagnostic |"),
        "{table}"
    );
    // Most calls first, ties by name.
    assert!(
        table.contains("| cadai | 3 | error fillet 2, error syntax 1, warning - 1 |"),
        "{table}"
    );
    assert!(
        table.contains("| build123d | 2 | error ValueError 1 |"),
        "{table}"
    );
    // Older traces (no `failed`, no `diagnostics`) load: nothing counted.
    let old = diagnostic_summary(&traces()).unwrap();
    assert_eq!(old["cadai"], json!({"failed": 0, "diagnostics": {}}));
    assert_eq!(old["build123d"], json!({"failed": 0, "diagnostics": {}}));
    let bad = json!({"sessions": [{"backend": "cadai", "calls": [
        {"kind": "ls", "diagnostics": [{"level": 1}]}]}]});
    assert!(diagnostic_summary(&[bad])
        .unwrap_err()
        .contains("diagnostics"));
}

#[test]
fn trace_report_prints_the_diagnostic_table() {
    let dir = std::env::temp_dir().join(format!("cadai-trace-diag-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("trace.json");
    std::fs::write(&path, diagnostic_traces()[0].to_string()).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trace_report"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("| cadai | 3 | error fillet 2, error syntax 1, warning - 1 |"),
        "{text}"
    );
}

// T185: the cause of fillet, chamfer and `max_fillet` errors. Each program below gives the
// error branch of `crates/cad-lang/src/eval.rs` that the T185 Research names for its key; most
// come from the cad-lang tests of that branch. The test evaluates them with cadai and formats
// the error as `cad eval` prints it (`cad: <file>: <error>`). The "selected from another
// shape" error has no case: its first backticked word is the user's variable, so its op is
// `other` (T181) and it gets no cause.

/// The cad-lang test of this program and the cause key it gives.
const CAUSE_CASES: [(&str, &str); 21] = [
    // fillet_diagnosis.rs: a seam alone.
    (
        "no-sharp-edge",
        r#"p = box(40, 40, 10)
h = p.hole(p.face(">Z"), at=[20, 20, 10], diameter=6, through=true)
r = h.edges("%LINE", created_by=h).fillet(0.5)
"#,
    ),
    // contact_by_earlier_fillet.rs
    (
        "contact-at-earlier-round",
        r#"h = 67
c = 40
ro = 24
ri = 11
a = 7
b = 2
xb = ro - c * tan(a)
outer = polyline([[-xb, 0], [xb, 0], [ro, c], arc([0, c + ro], [-ro, c]), [-xb, 0]], plane=XZ)
slot = rect(2 * ri, c + 1, center=true, plane=XZ).move(0, 0, (c - 1) / 2) + circle(ri, at=[0, c], plane=XZ)
yt = 10 * cos(b)
zt = 10 - 10 * sin(b)
ytop = yt + (70 - zt) * tan(b)
side = extrude(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), 60, symmetric=true)
arms = extrude(outer, 40, symmetric=true) & side
hub = arms + cylinder(13, h - c).move(0, 0, c)
cut = hub - extrude(slot, 40, symmetric=true)
cc = (cut.edges(created_by=hub) - cut.edges(">Z") - cut.edges("|Z") - cut.edges(created_by=cut)).fillet(2)
rest = cc.edges() - cc.edges(created_by=cc) - cc.edges(">Z") - (cc.edges(created_by=cut) & cc.edges(created_by=hub))
result = rest.fillet(2)
"#,
    ),
    // junction_at_earlier_round.rs REPRO (T227): the pocket edges run into the tangent end of
    // the `foot` round.
    (
        "junction-at-earlier-round",
        r#"body = cylinder(40, 10) + cylinder(11, 22)
foot = body.edges(max_x=11.5, min_x=-11.5, min_z=9.5, max_z=10.5).fillet(1)
pk = extrude(rect(30, 8).move(0, -4) - circle(11), 20).move(0, 0, 3).rotate(60, Z)
p = foot - pk
result = p.edges("|Z", created_by=pk).fillet(1)
"#,
    ),
    // later_solid_contact.rs (cad-cli): a boss added after the round touches at its end.
    (
        "later-solid-contact",
        r#"body = box(60, 24, 30, center=true).move(0, 0, 15)
rounded = body.edges(">Z").fillet(6)
boss = cylinder(13, 40).rotate(90, X).move(0, 20, 17)
withboss = rounded + boss
result = withboss.edges(created_by=boss).fillet(3)
"#,
    ),
    // max_fillet.rs CONTACT, as a fillet.
    (
        "tangent-contact",
        r#"c = 30
yc = sqrt(60 * 60 - c * c)
tx = c * 40 / 60
ty = yc * 20 / 60
outline = polyline([[tx, ty], arc([c + 20, 0], [tx, -ty]), arc([0, -(yc - 40)], [-tx, -ty]), arc([-c - 20, 0], [-tx, ty]), arc([0, yc - 40], [tx, ty])])
body = extrude(outline, 30)
tube = cylinder(13, 40).rotate(-90, X).move(0, -20, 17)
joined = body + tube
e = joined.edges(created_by=tube) & joined.edges(created_by=body)
r = e.fillet(2)
"#,
    ),
    // flush_cut_junction.rs
    (
        "flush-cut-junction",
        r#"plate = box(60, 30, 10)
boss = cylinder(15, 30).rotate(-90, X).move(60, 0, 20)
body = plate + boss
win = body - box(25, 10, 20).move(30, 10, 10 - 20)
f = win.fillet(win.edges(created_by=win), 1)
"#,
    ),
    // tangent_junction.rs: the plate with a spline end.
    (
        "tangent-junction",
        r#"plate = extrude(polyline([[0, -12.5], [100, -12.5], [100, 12.5], [10, 12.5], spline([[3, 0], [0, -12.5]])]), 6)
boss = cylinder(12.5, 20).move(100, 0, 0)
body = plate + boss
f = body.fillet(body.edges(created_by=plate, min_z=5.9, max_z=6.1) - body.edges(type="circle"), 2)
"#,
    ),
    // sliver_from_fillet.rs
    (
        "sliver-from-round",
        r#"web_prof = polyline([[0, 0], [0, 40], arc([4.565294762957869, 60.873130096444484], [17.427502400923856, 77.93458053225552]), arc([63.64966391672016, 107.66967283994254], [116.22034189128703, 123.70051021774091]), arc([144.0, 100], [118.45322245322245, 76.04989604989605]), arc([91.41762671916194, 66.35453149956057], [80, 40]), [80, 0], [0, 0]], plane=XZ)
web = extrude(web_prof, 20, symmetric=true)
boss = cylinder(25, 50, center=true).rotate(90, X).move(120, 0, 100)
body = web + boss
a = body.fillet(body.edges(created_by=boss) & body.edges(created_by=web), 4)
result = a.chamfer(a.edges() - a.edges(created_by=a), 4)
"#,
    ),
    // sliver_fillet.rs; runs with the kernel fault `FilletFails` (`cause_error`).
    (
        "sliver-from-cut",
        r#"s = sqrt(40 * 40 + 46 * 46)
nx = 8 * 46 / s
nz = 8 * 40 / s
xb = 35 + nx + 40 * (46 + nz - 8) / 46
xc = 35 + nx + 40 * (46 + nz - 52) / 46
side0 = polygon([[-30, 46], [35, 46], [75, 0], [112, 0], [112, 8], [xb, 8], [xc, 52], [112, 52], [112, 60], [-30, 60]], plane=XZ)
side = side0.fillet2d(20, at=[[35, 46], [75, 0]]).fillet2d(10, at=[[xb, 8], [xc, 52]])
body = extrude(side, 60, symmetric=true) & extrude(hull([circle(25), circle(12, at=[100, 0])]), 60)
c = 69 / 0.87
win = (hull([circle(17), circle(17 - 0.13 * c, at=[c, 0])]) - circle(26)).fillet2d(5)
w = body.pocket(win.move(0, 0, 60), through=true)
f = w.edges(min_z=45, max_z=46.5, min_x=20, max_x=40, min_y=-14, max_y=14).fillet(2)
"#,
    ),
    // full_round.rs: the slot end.
    (
        "face-two-radii-wide",
        r#"b = box(40, 20, 10) - translate(box(10, 4, 20), 15, 8, -5)
result = b.edges("|Z", min_x=14, max_x=16, min_y=7, max_y=13).fillet(2)
"#,
    ),
    // fillet_diagnosis.rs: the cube, radius 6.
    (
        "overlapping-rounds",
        "b = box(10, 10, 10)\nround = b.fillet(b.edges(), 6)\n",
    ),
    // mixed_fix_tried.rs: the two steps fail at distance 4.
    (
        "mixed-convexity",
        r#"sph = sphere(35).move(110, 50, 25) & box(80, 80, 50).move(70, 10, 0)
slab = box(110, 40, 10).move(0, 10, 40)
body = sph + slab
result = body.edges(min_x=70, min_z=1).chamfer(4)
"#,
    ),
    // One box edge, radius 20 on faces 10 wide.
    (
        "narrow-side-face",
        "b = box(10, 10, 10)\nr = b.edges(\">Z\", min_y=9).fillet(20)\n",
    ),
    // One box edge, negative radius.
    (
        "end-wall",
        "b = box(10, 10, 10)\nr = b.edges(\">Z\", min_y=9).fillet(-1)\n",
    ),
    // rim_kink_fillet.rs, 7°.
    (
        "shallow-kink",
        r#"xb = 24 - 40 * tan(7)
outer = polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)
body = extrude(outer, 20, symmetric=true)
pocket = extrude(rect(80, 60, center=true, plane=XZ).move(0, 0, 40) - rect(36, 80, center=true, plane=XZ).move(0, 0, 40), 12, symmetric=true) & box(80, 12, 25).move(-40, -6, 20)
p = body - pocket
rim = p.edges(created_by=pocket) & p.edges(convex=true)
result = rim.fillet(2)
"#,
    ),
    // The cube, chamfer 6 (no pair diagnosis for a chamfer).
    (
        "fail-together",
        "b = box(10, 10, 10)\nr = b.chamfer(b.edges(), 6)\n",
    ),
    // overhang_ledge.rs CLEVIS.
    (
        "narrow-end-face",
        r##"outline = hull([circle(20, plane=XZ), circle(14, at=[0, 44], plane=XZ)])
half = outline & rect(30, 46, plane=plane([0, 0, -20], normal=[0, -1, 0]))
lower = revolve(half)
upper = outline & rect(60, 40, plane=plane([-30, 0, 26], normal=[0, -1, 0]))
tang = extrude(upper, 12, symmetric=true)
body = lower + tang
f = body.fillet(body.edges("#Y", min_z=27), 2)
"##,
    ),
    // fillet_diagnosis.rs STEP.
    (
        "edges-fail-alone",
        r#"base = box(40, 20, 10)
s = base + box(10, 20, 2).move(0, 0, 10)
r = s.edges("|Y", min_x=9).fillet(3)
"#,
    ),
    // max_fillet.rs CONTACT.
    (
        "no-radius",
        r#"c = 30
yc = sqrt(60 * 60 - c * c)
tx = c * 40 / 60
ty = yc * 20 / 60
outline = polyline([[tx, ty], arc([c + 20, 0], [tx, -ty]), arc([0, -(yc - 40)], [-tx, -ty]), arc([-c - 20, 0], [-tx, ty]), arc([0, yc - 40], [tx, ty])])
body = extrude(outline, 30)
tube = cylinder(13, 40).rotate(-90, X).move(0, -20, 17)
joined = body + tube
e = joined.edges(created_by=tube) & joined.edges(created_by=body)
m = max_fillet(e)
"#,
    ),
    // max_fillet.rs: a bad tolerance.
    (
        "bad-tol",
        "b = box(10, 10, 10)\nr = b.edges(\">Z\").max_fillet(tol=-1)\n",
    ),
    // One box edge, chamfer 20: OCCT fails, no diagnosis.
    (
        "kernel",
        "b = box(10, 10, 10)\nr = b.edges(\">Z\", min_y=9).chamfer(20)\n",
    ),
];

/// `b = box(40, 30, 10)` / `r = b.edges("|Z").fillet(15)`, run with `cad eval m.cad --timeout
/// 0.0005` at c39fd41 (a deadline cannot be reproduced reliably in a test).
const FILLET_TIMEOUT: &str = "Exit code 1\ncad: tog4.cad: line 2, col 19: the kernel did not finish `fillet` within the time limit of 0.0005 s of this run (stopped after 0.001 s; `fillet` ran 0 s). Way out: a smaller size, fewer edges per call (round the long chains first), or round before the booleans that make complex edges. To allow more time: `--timeout <seconds>` on the `cad` command, or the MCP `eval` argument `timeout`. Hint: Follow the way out in the message, or raise the time limit.";

/// The `shallow-kink` case of [`CAUSE_CASES`], run with `cad eval kink.cad` at c39fd41 on the
/// Homebrew OCCT.
const FILLET_KINK: &str = "Exit code 1\ncad: kink.cad: line 7, col 14: `fillet` in `result` failed on 12 edges [line (length 20.1502) at (-22.7722, -6, 30), line (length 12) at (-21.5443, 0, 20), line (length 20.1502) at (-22.7722, 6, 30), line (length 20.1502) at (22.7722, 6, 30), line (length 12) at (21.5443, 0, 20), line (length 20.1502) at (22.7722, -6, 30), and 6 more]: the selected edges cross a shallow convex kink of the part, where two faces meet at a small angle (kink 7° at (-24, -6, 40), 7° at (-24, 6, 40)). The rounds on the two sides of such a kink cannot meet at that corner, so no radius helps. The largest radius that works here: R≈0.35. Hint: Round that kink of the part first, with a radius larger than this one: in the 2D profile, `<profile>.fillet2d(5, at=[[-24, 40]])` (corners in XZ plane coordinates), or with a `fillet` of the kink edges before the cut that makes these edges. Then `fillet` these edges again.";

/// The output of `cad eval m.cad` for a program that fails: `cad: m.cad: <error>`.
fn cad_error(kernel: &impl cad_kernel::Kernel, src: &str) -> String {
    match cad_lang::eval(kernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => format!("Exit code 1\ncad: m.cad: {e}"),
    }
}

/// The `cad eval` output of the cause case `key` (`src`). OCCT fails the round over the
/// sliver of `sliver-from-cut` on arm64 and rounds it on x86_64 (T233): that case runs with
/// the kernel fault `FilletFails`, which fails every fillet as OCCT does there.
fn cause_error(key: &str, src: &str) -> String {
    if key == "sliver-from-cut" {
        let k = cad_kernel::fault::Faulty {
            inner: cad_kernel::OcctKernel,
            fault: cad_kernel::fault::Fault::FilletFails,
        };
        return cad_error(&k, src);
    }
    cad_error(&cad_kernel::OcctKernel, src)
}

/// The patched OCCT 7.9.3 rounds the 7° rim (see `crates/cad-lang/tests/rim_kink_fillet.rs`).
fn kink_rounds() -> bool {
    let info = cad_kernel::occt::info();
    info.patched && info.version == "7.9.3"
}

#[test]
fn every_fillet_error_branch_gives_its_cause() {
    // The cases cover the allowlist: each key has a real output.
    let mut covered: Vec<&str> = CAUSE_CASES.iter().map(|(key, _)| *key).collect();
    covered.push("timeout");
    // Needs a test hook: `faulty_contours_of_a_stopped_search_have_their_cause`.
    covered.push("faulty-contours");
    covered.sort_unstable();
    let mut keys = fillet_causes();
    keys.sort_unstable();
    assert_eq!(covered, keys, "every allowlisted key has a case");
    assert!(!keys.contains(&"other"), "`other` is the fallback, no key");
    let mut wrong = Vec::new();
    for (key, src) in CAUSE_CASES {
        // The patched OCCT rounds the 7° rim: there the copied output stands in.
        let output = if key == "shallow-kink" && kink_rounds() {
            FILLET_KINK.to_owned()
        } else {
            cause_error(key, src)
        };
        // T197: the geometry class of `edges-fail-alone` has its own checks.
        let got: Vec<Diagnostic> = cad_diagnostics(&output)
            .into_iter()
            .map(|d| Diagnostic {
                edge_kinds: None,
                radius_ratio: None,
                ..d
            })
            .collect();
        let op = if key == "no-radius" || key == "bad-tol" {
            "max_fillet"
        } else if [
            "fail-together",
            "kernel",
            "mixed-convexity",
            "sliver-from-round",
        ]
        .contains(&key)
        {
            "chamfer"
        } else {
            "fillet"
        };
        if got != vec![Diagnostic::with_cause("error", op, key)] {
            wrong.push(format!("{key}: got {got:?} for\n{output}"));
        }
    }
    let got = cad_diagnostics(FILLET_TIMEOUT);
    if got != vec![Diagnostic::with_cause("error", "fillet", "timeout")] {
        wrong.push(format!("timeout: got {got:?}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// T265: a stopped cause search that names OCCT's faulty contours has its own key. The
/// search is stopped by the probe hang hook of `crates/cad-lang/tests/fillet_probe_hang.rs`
/// (block with a boss, all edges but the boss top with R2: OCCT reports 4 faulty contours,
/// `crates/cad-kernel/tests/fillet_faults.rs`).
#[test]
fn faulty_contours_of_a_stopped_search_have_their_cause() {
    use cad_kernel::deadline::Scope;
    use cad_kernel::testing::{self, HANG_GUARD};
    let src = "body = box(48, 22, 51).move(-24, -11, 0)\n\
               boss = cylinder(13, 16).move(0, 0, 51)\n\
               p = body + boss\n\
               result = p.fillet(p.edges() - p.edges(\">Z\"), 2)\n";
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        testing::set_limits_lifted(Some(false));
        let _scope = Scope::start(2 * HANG_GUARD);
        testing::inject_window_end_at("fillet", 2);
        let _ = tx.send(cad_error(&cad_kernel::OcctKernel, src));
    });
    let output = rx.recv_timeout(HANG_GUARD).expect("eval returns");
    assert!(output.contains("stopped its search"), "{output}");
    assert_eq!(
        cad_diagnostics(&output),
        vec![Diagnostic::with_cause("error", "fillet", "faulty-contours")],
        "{output}"
    );
}

/// T299: a stopped fillet whose quarter-size trial stalls too keeps the cause `timeout`. The
/// hook of `crates/cad-lang/tests/fillet_stall_any_size.rs` stops the fillet and its trial.
#[test]
fn a_fillet_that_stalls_at_any_size_is_a_timeout() {
    use cad_kernel::deadline::Scope;
    use cad_kernel::testing::{self, HANG_GUARD};
    let src = "a = box(10, 10, 10)\nr = a.fillet(a.edges(\"|Z\"), 1)\n";
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        testing::set_limits_lifted(Some(false));
        let _scope = Scope::start(2 * HANG_GUARD);
        testing::inject_window_end_then_hangs("fillet", 1);
        let _ = tx.send(cad_error(&cad_kernel::OcctKernel, src));
    });
    let output = rx.recv_timeout(HANG_GUARD).expect("eval returns");
    assert!(output.contains("unlikely to help"), "{output}");
    assert_eq!(
        cad_diagnostics(&output),
        vec![Diagnostic::with_cause("error", "fillet", "timeout")],
        "{output}"
    );
}

#[test]
fn unknown_fillet_message_is_other_and_other_ops_have_no_cause() {
    // A fillet that returns its input (injected; OCCT does not do it here) has no key.
    let k = cad_kernel::fault::Faulty {
        inner: cad_kernel::OcctKernel,
        fault: cad_kernel::fault::Fault::FilletKeepsInput,
    };
    let output = cad_error(&k, "result = box(10, 10, 10).edges(\"|Z\").fillet(1)\n");
    // T192: the template is the format string of `Eval::changed` (crates/cad-lang/src/eval.rs)
    // with `what` = "`fillet`", plus the note the fillet error path appends to the message
    // (`Largest::Found`, "The largest radius that works here: R≈{}."), after the T192 rules:
    // backticked spans `_`, the `(same ...)` group `(_)`, the radius `#`.
    assert_eq!(
        cad_diagnostics(&output),
        vec![Diagnostic::with_template(
            "error",
            "fillet",
            "`_` in `_` returned the part unchanged (_): the kernel reported success but did \
             nothing. The largest radius that works here: R≈#."
        )],
        "{output}"
    );
    // Other ops: no cause, also not in the published call.
    assert_eq!(cad_diagnostics(USER_VARIABLE), diag(&[("error", "other")]));
    let events = claude_call("cad eval x.cad", USER_VARIABLE, Some(true));
    let published = claude_trace(&events).unwrap()[0].to_json();
    assert_eq!(
        published["diagnostics"],
        json!([{"level": "error", "op": "other"}])
    );
}

#[test]
fn fillet_cause_reaches_the_trace_without_names_or_numbers() {
    let src = "zebrabracket = box(10, 10, 10)\n\
               zebraedge = zebrabracket.edges(\">Z\", min_y=9).chamfer(20)\n";
    let output = cad_error(&cad_kernel::OcctKernel, src);
    assert!(output.contains("zebraedge"), "{output}");
    let expected = json!([{"level": "error", "op": "chamfer", "cause": "kernel"}]);
    let claude = claude_trace(&claude_call("cad eval z.cad", &output, Some(true))).unwrap();
    let codex = codex_trace(&codex_call("cad eval z.cad", &output, 1)).unwrap();
    for call in [&claude[0], &codex[0]] {
        let published = call.to_json();
        assert_eq!(published["diagnostics"], expected, "{published}");
        let text = published.to_string();
        for secret in ["zebra", "z.cad", "BRepFilletAPI"] {
            assert!(!text.contains(secret), "{secret}: {text}");
        }
    }
}

fn cause_traces() -> Vec<serde_json::Value> {
    let e = |op: &str, cause: &str| json!({"level": "error", "op": op, "cause": cause});
    vec![json!({"sessions": [
        {"suite": "tasks", "unit": "cube", "backend": "cadai", "error": null, "calls": [
            d("cad eval", true, json!([e("fillet", "overlapping-rounds")])),
            d("cad eval", true, json!([e("fillet", "overlapping-rounds")])),
            d("cad eval", true, json!([e("fillet", "shallow-kink")])),
            // An older trace line: no `cause`.
            d("cad eval", true, json!([{"level": "error", "op": "fillet"}])),
        ]},
    ]})]
}

#[test]
fn diagnostic_summary_counts_fillet_causes() {
    let s = diagnostic_summary(&cause_traces()).unwrap();
    assert_eq!(
        s["cadai"],
        json!({"failed": 4, "diagnostics": {
            "error fillet/overlapping-rounds": 2,
            "error fillet/shallow-kink": 1,
            "error fillet": 1}})
    );
    let table = diagnostic_markdown(&s);
    assert!(
        table.contains(
            "| cadai | 4 | error fillet/overlapping-rounds 2, error fillet 1, \
             error fillet/shallow-kink 1 |"
        ),
        "{table}"
    );
    let bad = json!({"sessions": [{"backend": "cadai", "calls": [
        {"kind": "ls", "diagnostics": [{"level": "error", "op": "fillet", "cause": 3}]}]}]});
    assert!(diagnostic_summary(&[bad])
        .unwrap_err()
        .contains("diagnostics"));
}

#[test]
fn trace_report_prints_the_cause_next_to_the_op() {
    let dir = std::env::temp_dir().join(format!("cadai-trace-cause-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("trace.json");
    std::fs::write(&path, cause_traces()[0].to_string()).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trace_report"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("error fillet/overlapping-rounds 2"), "{text}");
    assert!(text.contains("error fillet 1"), "{text}");
}

/// T188: one program per `polyline`/`polygon` error branch of `crates/cad-lang/src/eval.rs`
/// and the kernel's `make_profile` (listed in the T188 Research), each with the cause key the
/// message must give. The key names the mistake of the program, not cadai's output.
const PROFILE_CAUSE_CASES: [(&str, &str, &str); 17] = [
    // The closing side [20, 5]–[0, 0] crosses the side [10, 0]–[10, 10].
    (
        "crosses-itself",
        "polyline",
        "p = polyline([[0, 0], [10, 0], [10, 10], [20, 5]])",
    ),
    // Sides [10, 0]–[0, 5] and [10, 5]–[0, 0] cross.
    (
        "crosses-itself",
        "polyline",
        "p = polyline([[0, 0], [10, 0], [0, 5], [10, 5], [0, 0]])",
    ),
    (
        "crosses-itself",
        "polygon",
        "p = polygon([[0, 0], [10, 0], [0, 5], [10, 5]])",
    ),
    // Corner [10, 0] twice.
    (
        "touches-itself",
        "polygon",
        "p = polygon([[0, 0], [10, 0], [10, 5], [10, 0], [0, 5]])",
    ),
    // Three points on the x axis.
    (
        "no-area",
        "polygon",
        "p = polygon([[0, 0], [10, 0], [20, 0]])",
    ),
    (
        "too-few-points",
        "polygon",
        "p = polygon([[0, 0], [10, 0]])",
    ),
    (
        "too-few-points",
        "polyline",
        "p = polyline([[0, 0], [10, 0]])",
    ),
    (
        "starts-with-arc",
        "polyline",
        "p = polyline([tangent_arc([10, 5]), [0, 0], [10, 0]])",
    ),
    (
        "starts-with-arc",
        "polyline",
        "p = polyline([arc([5, 5], [10, 0]), [0, 0]])",
    ),
    (
        "point-3d",
        "polyline",
        "p = polyline([[0, 0], [10, 0], tangent_arc([10, 5, 0]), [0, 0]])",
    ),
    (
        "point-3d",
        "polyline",
        "p = polyline([[0, 0], [10, 0], arc([5, 5, 0], [10, 5, 0]), [0, 0]])",
    ),
    (
        "point-3d",
        "polyline",
        "p = polyline([[0, 0], [10, 0, 0], [10, 5], [0, 0]])",
    ),
    (
        "straight-sides-only",
        "polygon",
        "p = polygon([[0, 0], [10, 0], arc([12, 2], [10, 4]), [0, 4]])",
    ),
    // [10, 0] twice in a row.
    (
        "repeated-point",
        "polyline",
        "p = polyline([[0, 0], [10, 0], [10, 0], [10, 5], [0, 0]])",
    ),
    // The arc's middle point [15, 0] is on the line from [10, 0] to [20, 0].
    (
        "straight-arc",
        "polyline",
        "p = polyline([[0, 0], [10, 0], arc([15, 0], [20, 0]), [0, 5], [0, 0]])",
    ),
    (
        "unknown-argument",
        "polyline",
        "p = polyline([[0, 0], [10, 0], [10, 5], [0, 0]], close=true)",
    ),
    (
        "too-many-arguments",
        "polygon",
        "p = polygon([[0, 0], [10, 0], [10, 5]], XY, 3)",
    ),
];

/// A program of [`PROFILE_CAUSE_CASES`] with a shape statement after the profile.
fn profile_program(line: &str) -> String {
    format!("{line}\nresult = extrude(p, 3)\n")
}

#[test]
fn every_profile_error_branch_gives_its_cause() {
    let mut covered: Vec<&str> = PROFILE_CAUSE_CASES.iter().map(|(key, ..)| *key).collect();
    covered.sort_unstable();
    covered.dedup();
    let mut keys = profile_causes();
    keys.sort_unstable();
    assert_eq!(covered, keys, "every allowlisted key has a case");
    let mut wrong = Vec::new();
    for (key, op, line) in PROFILE_CAUSE_CASES {
        let output = cad_error(&cad_kernel::OcctKernel, &profile_program(line));
        let got = cad_diagnostics(&output);
        if got != vec![Diagnostic::with_cause("error", op, key)] {
            wrong.push(format!("{key}: got {got:?} for\n{output}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

#[test]
fn fillet_cause_keys_are_documented() {
    let readme = include_str!("../../bench/README.md");
    for key in fillet_causes() {
        assert!(
            readme.contains(&format!("`{key}`")),
            "{key} not in bench/README.md"
        );
    }
    // T250: the junction at an earlier round's face has its own key.
    assert!(
        fillet_causes().contains(&"junction-at-earlier-round"),
        "{:?}",
        fillet_causes()
    );
}

#[test]
fn profile_cause_keys_are_documented() {
    let readme = include_str!("../../bench/README.md");
    for key in profile_causes() {
        assert!(
            readme.contains(&format!("`{key}`")),
            "{key} not in bench/README.md"
        );
    }
    // T193: `polyline` closes itself, so no message gives `open-path`.
    assert!(!readme.contains("`open-path`"), "bench/README.md");
}

#[test]
fn arc_item_errors_keep_their_own_op_and_have_no_cause() {
    // These messages name the arc first: the trace already tells them apart from `polyline`.
    let cases = [
        (
            "tangent_arc",
            "p = polyline([[0, 0], tangent_arc([10, 5]), [0, 0]])",
        ),
        (
            "tangent_arc",
            "p = polyline([[0, 0], [10, 0], tangent_arc([20, 0]), [0, 0]])",
        ),
        (
            "radius_arc",
            "p = polyline([[0, 0], [10, 0], radius_arc([10, 10], 2), [0, 0]])",
        ),
    ];
    for (op, line) in cases {
        let output = cad_error(&cad_kernel::OcctKernel, &profile_program(line));
        assert_eq!(cad_diagnostics(&output), diag(&[("error", op)]), "{output}");
    }
    // A profile message that matches no phrase.
    let unknown = "Exit code 1\ncad: m.cad: line 1, col 5: `polygon` in `p` failed: \
                   make_profile(3 segments) failed: something new. Hint: A profile is one \
                   closed region: `polygon` closes itself, `polyline` must end at its first \
                   point; sides must not cross and the points must enclose an area.";
    // T192: cause `other` carries the message template.
    assert_eq!(
        cad_diagnostics(unknown),
        vec![Diagnostic::with_template(
            "error",
            "polygon",
            "`_` in `_` failed: make_profile(_) failed: something new."
        )]
    );
}

#[test]
fn profile_cause_reaches_the_trace_without_names_or_numbers() {
    // Corner [17, 0] twice: the message names the corner.
    let src = "zebraoutline = polyline([[0, 0], [17, 0], [17, 9], [17, 0], [0, 9]])\n\
               zebrabody = extrude(zebraoutline, 3)\n";
    let output = cad_error(&cad_kernel::OcctKernel, src);
    assert!(output.contains("zebraoutline"), "{output}");
    assert!(output.contains("17"), "{output}");
    let expected = json!([{"level": "error", "op": "polyline", "cause": "touches-itself"}]);
    let claude = claude_trace(&claude_call("cad eval z.cad", &output, Some(true))).unwrap();
    let codex = codex_trace(&codex_call("cad eval z.cad", &output, 1)).unwrap();
    for call in [&claude[0], &codex[0]] {
        let published = call.to_json();
        assert_eq!(published["diagnostics"], expected, "{published}");
        let text = published.to_string();
        for secret in ["zebra", "z.cad", "17", "make_profile"] {
            assert!(!text.contains(secret), "{secret}: {text}");
        }
    }
}

#[test]
fn trace_report_prints_the_profile_cause() {
    let e = |op: &str, cause: &str| json!({"level": "error", "op": op, "cause": cause});
    let trace = json!({"sessions": [
        {"suite": "tasks", "unit": "cube", "backend": "cadai", "error": null, "calls": [
            d("cad eval", true, json!([e("polyline", "no-area")])),
            d("cad eval", true, json!([e("polyline", "no-area")])),
            d("cad eval", true, json!([e("polygon", "crosses-itself")])),
            // An older trace line: no `cause`.
            d("cad eval", true, json!([{"level": "error", "op": "polyline"}])),
        ]},
    ]});
    let dir = std::env::temp_dir().join(format!("cadai-trace-profile-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("trace.json");
    std::fs::write(&path, trace.to_string()).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trace_report"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("error polyline/no-area 2"), "{text}");
    assert!(text.contains("error polygon/crosses-itself 1"), "{text}");
    assert!(text.contains("error polyline 1"), "{text}");
}

/// T192: `message_template` rules on a crafted `other` message: nested groups, a number with
/// a decimal point and one with an exponent, the cut at ` Hint: `.
#[test]
fn other_message_gives_its_template() {
    let output = "Exit code 1\ncad: m.cad: line 2, col 7: `fillet` in `zebra` failed: odd \
                  [line (length 2.5) at (1, 2, 3)] near (4, [5, 6]) with r=0.25 and 1e-7 tol. \
                  Hint: try 9 or `y`.";
    assert_eq!(
        cad_diagnostics(output),
        vec![Diagnostic::with_template(
            "error",
            "fillet",
            "`_` in `_` failed: odd [_] near (_) with r=# and #e-# tol."
        )]
    );
    // Cut to 200 chars.
    let long = format!(
        "cad: m.cad: line 1, col 1: `chamfer` failed: {}. Hint: x",
        "word ".repeat(100)
    );
    let got = cad_diagnostics(&long);
    let template = got[0].template.clone().expect("a template");
    assert_eq!(template.chars().count(), 200, "{template}");
    assert!(template.starts_with("`_` failed: word word "), "{template}");
    // A named cause and an op without cause: no template.
    assert_eq!(cad_diagnostics(FILLET_TIMEOUT)[0].template, None);
    assert_eq!(cad_diagnostics(REMOVED_NOTHING)[0].template, None);
}

/// T192: real `cad eval` errors with cause `other` whose program holds a user variable name,
/// statements and coordinates. The published trace keeps none of them.
#[test]
fn other_template_reaches_the_trace_without_names_or_numbers() {
    // A fillet that returns its input (fault kernel): the message names the statement and
    // prints face count, volume and area of the moved box.
    let k = cad_kernel::fault::Faulty {
        inner: cad_kernel::OcctKernel,
        fault: cad_kernel::fault::Fault::FilletKeepsInput,
    };
    let fillet = cad_error(
        &k,
        "zebrapart = move(box(17, 23, 29), 41, 53, 67)\n\
         zebraround = zebrapart.edges(\"|Z\").fillet(1.5)\n",
    );
    // A profile far out of range: OCCT fails to build it (StdFail_NotDone), no named cause.
    let polygon = cad_error(
        &cad_kernel::OcctKernel,
        "zebraoutline = polygon([[0, 0], [17e307, 0], [17e307, 9e307]])\n\
         zebrabody = extrude(zebraoutline, 3)\n",
    );
    for (op, output) in [("fillet", &fillet), ("polygon", &polygon)] {
        assert!(output.contains("zebra"), "{output}");
        let claude = claude_trace(&claude_call("cad eval z.cad", output, Some(true))).unwrap();
        let codex = codex_trace(&codex_call("cad eval z.cad", output, 1)).unwrap();
        for call in [&claude[0], &codex[0]] {
            let published = call.to_json();
            let item = &published["diagnostics"][0];
            assert_eq!(item["op"], op, "{published}");
            assert_eq!(item["cause"], "other", "{published}");
            let template = item["template"].as_str().expect("a template");
            assert!(
                !template.contains(|c: char| c.is_ascii_digit()),
                "{template}"
            );
            let text = published.to_string();
            for secret in ["zebra", "z.cad", "|Z", "box("] {
                assert!(!text.contains(secret), "{secret}: {text}");
            }
        }
    }
    assert!(fillet.contains("in `zebraround`"), "{fillet}");
}

fn template_traces() -> Vec<serde_json::Value> {
    let t = |op: &str, template: &str| json!({"level": "error", "op": op, "cause": "other", "template": template});
    vec![json!({"sessions": [
        {"suite": "tasks", "unit": "cube", "backend": "cadai", "error": null, "calls": [
            d("cad eval", true, json!([t("fillet", "A (_)."), t("fillet", "A (_).")])),
            d("cad eval", true, json!([t("fillet", "A (_).")])),
            d("cad eval", true, json!([t("fillet", "B `_`.")])),
            d("cad eval", true, json!([t("polygon", "A (_).")])),
            // A named cause, and `other` of an older trace: no template, not counted.
            d("cad eval", true, json!([{"level": "error", "op": "fillet", "cause": "timeout"}])),
            d("cad eval", true, json!([{"level": "error", "op": "fillet", "cause": "other"}])),
        ]},
    ]})]
}

#[test]
fn template_summary_counts_other_templates() {
    let s = template_summary(&template_traces()).unwrap();
    // The first call has the same template twice: it counts once.
    assert_eq!(
        s["cadai"],
        json!({
            "error fillet/other: A (_).": 2,
            "error fillet/other: B `_`.": 1,
            "error polygon/other: A (_).": 1})
    );
    let table = template_markdown(&s);
    let first = table
        .find("| cadai | 2 | error fillet/other: A (_). |")
        .expect(&table);
    let second = table
        .find("| cadai | 1 | error fillet/other: B `_`. |")
        .expect(&table);
    assert!(first < second, "most calls first: {table}");
    let bad = json!({"sessions": [{"backend": "cadai", "calls": [
        {"kind": "ls", "diagnostics": [{"level": "error", "op": "fillet", "cause": "other",
                                        "template": 3}]}]}]});
    assert!(template_summary(&[bad]).unwrap_err().contains("template"));
}

#[test]
fn trace_report_prints_the_template_table() {
    let dir = std::env::temp_dir().join(format!("cadai-trace-template-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("trace.json");
    std::fs::write(&path, template_traces()[0].to_string()).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trace_report"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    let first = text
        .find("| cadai | 2 | error fillet/other: A (_). |")
        .expect(&text);
    let second = text
        .find("| cadai | 1 | error polygon/other: A (_). |")
        .expect(&text);
    assert!(first < second, "{text}");
    // The diagnostic table stays as it is.
    assert!(text.contains("error fillet/other 4"), "{text}");
}

#[test]
fn template_is_documented() {
    let readme = include_str!("../../bench/README.md");
    assert!(readme.contains("`template`"), "bench/README.md");
    assert!(
        readme.contains("`<level> <op>/other: <template>`"),
        "bench/README.md"
    );
}

/// T197: a line edge case. The convex edge at the top (z = 12) and the concave edge at the
/// bottom (z = 10) of the 2 high step wall at x = 10 both need room on that wall: two rounds
/// of radius r fit only while 2r ≤ 2, so the largest radius that works is 1 (analytic). The
/// requested radius 3 is above the wall height, so each of them fails alone; ratio 1/3.
const FAIL_ALONE_STEP: &str = "zebrabase = box(40, 20, 10)\n\
     zebrastep = zebrabase + box(10, 20, 2).move(0, 0, 10)\n\
     zebraround = zebrastep.edges(\"|Y\", min_x=9).fillet(3)\n";

/// T197: a circle edge case, the same wall as a 2 high boss of radius 5: the rim (z = 12)
/// and the root (z = 10) circles fit together only while 2r ≤ 2 → largest radius 1, ratio
/// 1/3.
const FAIL_ALONE_BOSS: &str = "zebraplate = box(40, 40, 10)\n\
     zebraboss = zebraplate + cylinder(5, 2).move(20, 20, 10)\n\
     zebrarim = zebraboss.edges(\"%CIRCLE\").fillet(3)\n";

/// The one diagnostic of a cadai error output.
fn only_diagnostic(output: &str) -> Diagnostic {
    let got = cad_diagnostics(output);
    assert_eq!(got.len(), 1, "{output}");
    got.into_iter().next().unwrap()
}

fn kinds(words: &[&str]) -> Option<Vec<String>> {
    Some(words.iter().map(|w| w.to_string()).collect())
}

#[test]
fn fail_alone_line_and_circle_cases_give_their_class() {
    let chamfer = FAIL_ALONE_STEP.replace("fillet(3)", "chamfer(3)");
    for (src, op, kind, ratio) in [
        (FAIL_ALONE_STEP, "fillet", "line", Some("lt-0.5")),
        (FAIL_ALONE_BOSS, "fillet", "circle", Some("lt-0.5")),
        // A failed chamfer names no working size: no ratio.
        (chamfer.as_str(), "chamfer", "line", None),
    ] {
        let output = cad_error(&cad_kernel::OcctKernel, src);
        let got = only_diagnostic(&output);
        assert_eq!(
            (got.op.as_str(), got.cause.as_deref()),
            (op, Some("edges-fail-alone")),
            "{output}"
        );
        assert_eq!(got.edge_kinds, kinds(&[kind]), "{output}");
        assert_eq!(got.radius_ratio.as_deref(), ratio, "{output}");
    }
}

/// T244: the edges fail alone and no radius works for them; selected alone, they give the
/// `end-wall` error (`crates/cad-lang/tests/fail_alone_no_radius.rs`). Whether OCCT rounds
/// the rims alone depends on the build and the CPU (T246), so the check forces their failure
/// with the kernel fault `FilletFailsAtCurvedEndWalls`.
const FAIL_ALONE_END_WALL: &str = "b0 = circle(10)\n\
     b1 = circle(20, at=[70, 0])\n\
     plan = hull([b0, b1], radius=80)\n\
     body = extrude(plan, 12) + extrude(b0 + b1, 20)\n\
     pocketed = body.pocket((offset2d(plan, -3) - b0 - b1).move(0, 0, 12), 9)\n\
     result = pocketed.edges(created_by=pocketed).fillet(1.5)\n";

#[test]
fn fail_alone_without_a_radius_takes_the_cause_of_the_edges_alone() {
    let k = cad_kernel::fault::Faulty {
        inner: cad_kernel::OcctKernel,
        fault: cad_kernel::fault::Fault::FilletFailsAtCurvedEndWalls,
    };
    let output = cad_error(&k, FAIL_ALONE_END_WALL);
    assert_eq!(
        only_diagnostic(&output),
        Diagnostic::with_cause("error", "fillet", "end-wall"),
        "{output}"
    );
}

#[test]
fn fail_alone_class_reaches_the_trace_without_numbers_or_names() {
    for (src, kind) in [(FAIL_ALONE_STEP, "line"), (FAIL_ALONE_BOSS, "circle")] {
        let output = cad_error(&cad_kernel::OcctKernel, src);
        let claude = claude_trace(&claude_call("cad eval z.cad", &output, Some(true))).unwrap();
        let codex = codex_trace(&codex_call("cad eval z.cad", &output, 1)).unwrap();
        for call in [&claude[0], &codex[0]] {
            let published = call.to_json()["diagnostics"].clone();
            assert_eq!(
                published,
                json!([{"level": "error", "op": "fillet", "cause": "edges-fail-alone",
                        "edge_kinds": [kind], "radius_ratio": "lt-0.5"}]),
                "{output}"
            );
            let text = published.to_string();
            // Names, coordinates, lengths, radii and the found radius of the programs.
            for secret in [
                "zebra", "z.cad", "40", "20", "10", "12", "(3", " 3", ":3", "0.99", "R≈", "tags",
            ] {
                assert!(!text.contains(secret), "{secret}: {text}");
            }
        }
    }
}

/// `edges-fail-alone` message texts as cadai writes them (`crates/cad-lang/src/eval.rs`: the
/// "failed on {} edges. Tried alone ..." format with `describe_items`, then the note of
/// `with_largest_radius`), with chosen numbers. Ratios: 1.95/4 = 0.4875, 2/4 = 0.5,
/// 3.5/4 = 0.875, 3.8/4 = 0.95.
fn fail_alone_output(list: &str, note: &str) -> String {
    format!(
        "Exit code 1\ncad: m.cad: line 3, col 28: `fillet` in `r` failed on 5 edges. Tried \
         alone and with the selected edges they meet, these fail with radius 4: {list}. The \
         other edges work alone. These fail alone but work together with the selected edges \
         they meet; keep them in one selection: 1 edge [ellipse (length 7) at (1, 1, 1)].{note} \
         Hint: Leave the failing edges out (narrow the selector with `min_x=`... or \
         `created_by=`), fillet the rest first, then the failing ones with a smaller radius."
    )
}

#[test]
fn fail_alone_kinds_are_sorted_distinct_words_of_the_failing_list() {
    let list = "4 edges [spline (length 12.5) at (1, 2, 3) tags line, circle, line (length 3) \
                at (0, 0, 0), spline (length 2) at (5, 5, 5), and 1 more]";
    let got = only_diagnostic(&fail_alone_output(
        list,
        " The largest radius that works here: R≈1.95.",
    ));
    // The tag words and the edge of the "work together" list are not failing edges.
    assert_eq!(got.edge_kinds, kinds(&["line", "spline"]));
    assert_eq!(got.radius_ratio.as_deref(), Some("lt-0.5"));
}

#[test]
fn fail_alone_ratio_buckets() {
    let list = "2 edges [circle (radius 5) at (0, 0, 0), line (length 3) at (1, 0, 0)]";
    for (note, bucket) in [
        (
            " The largest radius that works here: R≈1.95.",
            Some("lt-0.5"),
        ),
        (" The largest radius that works here: R≈2.", Some("0.5-0.9")),
        (
            " The largest radius that works here: R≈3.5.",
            Some("0.5-0.9"),
        ),
        (
            " The largest radius that works here: R≈3.8.",
            Some("ge-0.9"),
        ),
        (
            " The largest radius that works here: R≈3.8 or a little more (the search stopped \
             at its limit of 20 s).",
            Some("ge-0.9"),
        ),
        (
            " cadai could not find a radius that works here (tried from 2 down to 0.0039).",
            Some("none"),
        ),
        (
            " cadai could not find a radius that works here within 20 s (tried from 2 down \
             to 0.5).",
            Some("none"),
        ),
        // The search stopped in the kernel: no note, no ratio.
        ("", None),
    ] {
        let got = only_diagnostic(&fail_alone_output(list, note));
        assert_eq!(got.cause.as_deref(), Some("edges-fail-alone"), "{note}");
        assert_eq!(got.edge_kinds, kinds(&["circle", "line"]), "{note}");
        assert_eq!(got.radius_ratio.as_deref(), bucket, "{note}");
    }
    // Other causes get no class.
    let other = only_diagnostic(&cad_error(
        &cad_kernel::OcctKernel,
        "b = box(10, 10, 10)\nround = b.fillet(b.edges(), 6)\n",
    ));
    assert_eq!(other.cause.as_deref(), Some("overlapping-rounds"));
    assert_eq!((other.edge_kinds, other.radius_ratio), (None, None));
}

fn fail_alone_traces() -> Vec<serde_json::Value> {
    let e = |kinds: serde_json::Value, ratio: Option<&str>| {
        let mut item = json!({"level": "error", "op": "fillet", "cause": "edges-fail-alone",
                              "edge_kinds": kinds});
        if let Some(ratio) = ratio {
            item["radius_ratio"] = json!(ratio);
        }
        item
    };
    vec![json!({"sessions": [
        {"suite": "modelmania", "unit": "2020-1", "backend": "cadai", "error": null, "calls": [
            d("cad eval", true, json!([e(json!(["line"]), Some("lt-0.5"))])),
            d("cad eval", true, json!([e(json!(["line"]), Some("lt-0.5"))])),
            d("cad eval", true, json!([e(json!(["circle", "line"]), Some("ge-0.9"))])),
            d("cad eval", true, json!([e(json!(["circle"]), None)])),
            // An older trace line: the cause without a class.
            d("cad eval", true, json!([{"level": "error", "op": "fillet",
                                        "cause": "edges-fail-alone"}])),
            // Other causes count nowhere here.
            d("cad eval", true, json!([{"level": "error", "op": "fillet",
                                        "cause": "overlapping-rounds"}])),
        ]},
    ]})]
}

#[test]
fn fail_alone_summary_counts_calls_per_class() {
    let s = fail_alone_summary(&fail_alone_traces()).unwrap();
    assert_eq!(
        s,
        json!({"cadai": {"line lt-0.5": 2, "circle+line ge-0.9": 1, "circle -": 1, "- -": 1}})
    );
    let table = fail_alone_markdown(&s);
    assert!(
        table.starts_with("| backend | calls | edge kinds | radius ratio |\n|---|---|---|---|\n"),
        "{table}"
    );
    let first = table.find("| cadai | 2 | line | lt-0.5 |").expect(&table);
    for row in [
        "| cadai | 1 | circle+line | ge-0.9 |",
        "| cadai | 1 | circle | - |",
        "| cadai | 1 | - | - |",
    ] {
        assert!(table.find(row).expect(&table) > first, "{table}");
    }
    let bad = json!({"sessions": [{"backend": "cadai", "calls": [
        {"kind": "cad eval", "diagnostics": [{"level": "error", "op": "fillet",
            "cause": "edges-fail-alone", "edge_kinds": "line"}]}]}]});
    assert!(fail_alone_summary(&[bad])
        .unwrap_err()
        .contains("edge_kinds"));
}

#[test]
fn trace_report_prints_the_fail_alone_table_and_loads_older_traces() {
    let dir = std::env::temp_dir().join(format!("cadai-trace-fail-alone-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("trace.json");
    let older = dir.join("older.json");
    std::fs::write(&path, fail_alone_traces()[0].to_string()).unwrap();
    std::fs::write(&older, diagnostic_traces()[0].to_string()).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trace_report"))
        .arg(&path)
        .arg(&older)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(
        text.contains("| backend | calls | edge kinds | radius ratio |"),
        "{text}"
    );
    assert!(text.contains("| cadai | 2 | line | lt-0.5 |"), "{text}");
    assert!(text.contains("error fillet/edges-fail-alone 5"), "{text}");
}

#[test]
fn fail_alone_keys_are_documented() {
    let readme = include_str!("../../bench/README.md");
    for key in [
        "`edge_kinds`",
        "`radius_ratio`",
        "`lt-0.5`",
        "`0.5-0.9`",
        "`ge-0.9`",
    ] {
        assert!(readme.contains(key), "{key} not in bench/README.md");
    }
}

/// The output of `cad eval m.cad`: on success one `warning: <message>` line per warning, on
/// failure `cad: m.cad: <error>`.
fn cad_output(src: &str) -> String {
    match cad_lang::eval(&cad_kernel::OcctKernel, src) {
        Ok(model) => model
            .warnings
            .iter()
            .map(|w| format!("warning: {w}\n"))
            .collect(),
        Err(e) => format!("Exit code 1\ncad: m.cad: {e}"),
    }
}

/// T200: one program per boolean cause a simple program reaches, with the level, op and
/// cause key that follow from its geometry (all boxes axis-aligned, corner at the origin
/// before `.move`).
const BOOLEAN_CAUSE_CASES: [(&str, &str, &str, &str); 7] = [
    // The 2 wide tool crosses the whole 20 deep plate at x 20..22: two pieces remain.
    (
        "error",
        "-",
        "splits-part",
        "plate = box(40, 20, 4)\nresult = plate - box(2, 30, 10).move(20, -5, -1)\n",
    ),
    // The tool at x 100..105 lies beside the plate (x 0..40).
    (
        "warning",
        "-",
        "removes-nothing",
        "plate = box(40, 20, 4)\nresult = plate - box(5, 5, 5).move(100, 0, 0)\n",
    ),
    // Boxes at x 0..10 and x 50..60 do not touch.
    (
        "error",
        "+",
        "separate-solids",
        "a = box(10, 10, 10)\nresult = a + box(10, 10, 10).move(50, 0, 0)\n",
    ),
    (
        "error",
        "union",
        "separate-solids",
        "a = box(10, 10, 10)\nresult = union(a, box(10, 10, 10).move(50, 0, 0))\n",
    ),
    // The 2 cube lies inside the 10 cube.
    (
        "warning",
        "+",
        "adds-nothing",
        "a = box(10, 10, 10)\nresult = a + box(2, 2, 2).move(4, 4, 4)\n",
    ),
    // The 20 cube at -5..15 covers the whole 10 cube.
    (
        "error",
        "-",
        "empty-result",
        "a = box(10, 10, 10)\nresult = a - box(20, 20, 20).move(-5, -5, -5)\n",
    ),
    // Boxes at x 0..10 and x 50..60 share no volume.
    (
        "error",
        "&",
        "empty-result",
        "a = box(10, 10, 10)\nresult = a & box(10, 10, 10).move(50, 0, 0)\n",
    ),
];

#[test]
fn boolean_programs_give_their_cause() {
    let mut wrong = Vec::new();
    for (level, op, key, src) in BOOLEAN_CAUSE_CASES {
        let output = cad_output(src);
        let got = cad_diagnostics(&output);
        if got != vec![Diagnostic::with_cause(level, op, key)] {
            wrong.push(format!("{key}: got {got:?} for\n{output}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// T200: messages no simple program reaches, built from the format strings of
/// `crates/cad-lang/src/eval.rs` (`check_union`, `check_cut`, `check_intersection`,
/// `connected_union`, `kernel_err`) and the kernel's `boolean` / `occt_err` /
/// `INVALID_BOOLEAN` and deadline texts (`crates/cad-kernel/src/lib.rs`).
const BOOLEAN_CAUSE_TEXTS: [(&str, &str, &str); 9] = [
    (
        "wrong-solid",
        "+",
        "cad: m.cad: line 3, col 12: `+` (union) in `result` gives a wrong solid: the kernel returned volume 900, but the union of `a` (volume 1000) and `b` (volume 8) must have volume V(a) + V(b) − V(a ∩ b) = 1004. The result is valid but material is lost or added. Hint: This is a kernel fault, not a modeling mistake.",
    ),
    // Holds "removed nothing from" too: `wrong-solid` comes first.
    (
        "wrong-solid",
        "difference",
        "cad: m.cad: line 3, col 10: `difference` in `result` gives a wrong solid: it removed nothing from `a`, although the tool `b` overlaps it by volume 8. The result is valid but wrong. Hint: This is a kernel fault, not a modeling mistake.",
    ),
    (
        "wrong-solid",
        "&",
        "cad: m.cad: line 3, col 12: `&` (intersection) in `result` gives a wrong solid: the kernel returned volume 2000, more than `a` (volume 1000) or `b` (volume 8). An intersection is never larger than an operand. Hint: This is a kernel fault, not a modeling mistake.",
    ),
    (
        "splits-part",
        "intersection",
        "cad: m.cad: line 3, col 10: `intersection` in `result` splits the part into 2 separate solids (or leaves pieces that touch only along an edge or at a point). One part must be one connected solid. Hint: The intersection keeps only the shared volume.",
    ),
    (
        "separate-solids",
        "+",
        "cad: m.cad: line 3, col 12: `+` (union) in `result` gives 3 separate solids: one operand has 4 solids (a pattern or a group), and not all of its copies (members) share a face with the single solid. One part must be one connected solid. Hint: Add a pattern or a group to a part only where every member touches it.",
    ),
    (
        "kernel",
        "-",
        "cad: m.cad: line 3, col 12: `-` (difference) failed: difference failed: OCCT raised Standard_Failure: BOPAlgo_AlertTooFewArguments. Coincident or tangent faces often cause this; move or resize one operand slightly. Hint: The kernel message says what is wrong; change the arguments or operands of this operation accordingly.",
    ),
    (
        "kernel",
        "+",
        "cad: m.cad: line 3, col 12: `+` (union) failed: union failed: the result fails BRepCheck_Analyzer (invalid topology or geometry). Coincident or tangent faces of the two operands often cause this (e.g. faces that touch along a curve): move or resize one operand slightly, or build the part in another order. Sizes below ~1e-6 or very large sizes cause it too. Hint: The kernel message says what is wrong; change the arguments or operands of this operation accordingly.",
    ),
    (
        "timeout",
        "-",
        "cad: m.cad: line 3, col 12: `-` (difference) failed: the kernel did not finish `difference` within the time limit of 0.5 s of this run (stopped after 0.6 s; `difference` ran 0.5 s). Hint: Follow the way out in the message, or raise the time limit.",
    ),
    (
        "other",
        "-",
        "cad: m.cad: line 3, col 12: `-` (difference) in `result` does something new. Hint: none.",
    ),
];

#[test]
fn boolean_message_texts_give_their_cause() {
    for (key, op, output) in BOOLEAN_CAUSE_TEXTS {
        let got = cad_diagnostics(output);
        assert_eq!(got.len(), 1, "{output}");
        assert_eq!(got[0].op, op, "{output}");
        assert_eq!(got[0].cause.as_deref(), Some(key), "{output}");
    }
    // Every allowlisted key has a program or a text case.
    let mut covered: Vec<&str> = BOOLEAN_CAUSE_CASES
        .iter()
        .map(|(_, _, key, _)| *key)
        .chain(BOOLEAN_CAUSE_TEXTS.iter().map(|(key, ..)| *key))
        .filter(|key| *key != "other")
        .collect();
    covered.sort_unstable();
    covered.dedup();
    let mut keys = boolean_causes();
    keys.sort_unstable();
    assert_eq!(covered, keys);
    for key in [
        "splits-part",
        "removes-nothing",
        "separate-solids",
        "adds-nothing",
        "wrong-solid",
        "kernel",
    ] {
        assert!(keys.contains(&key), "{key}");
    }
}

#[test]
fn boolean_cause_reaches_the_trace_without_names_or_numbers() {
    let cases = [
        // Splits: the tool crosses the 23 deep plate at x 17..19.
        "zebraplate = box(41, 23, 7)\nzebrapart = zebraplate - box(2, 37, 13).move(17, -3, -3)\n",
        // A warning that names both operands and their bboxes.
        "zebraplate = box(41, 23, 7)\nzebratool = box(3, 3, 3).move(170, 0, 0)\nzebrapart = zebraplate - zebratool\n",
        "zebraplate = box(41, 23, 7)\nzebratool = box(3, 3, 3).move(17, 9, 1)\nzebrapart = zebraplate + zebratool\n",
    ];
    for src in cases {
        let output = cad_output(src);
        assert!(output.contains("zebra"), "{output}");
        // The warnings name the operands' bboxes.
        if output.starts_with("warning:") {
            assert!(output.contains("41"), "{output}");
        }
        let claude = claude_trace(&claude_call("cad eval z.cad", &output, Some(true))).unwrap();
        let codex = codex_trace(&codex_call("cad eval z.cad", &output, 1)).unwrap();
        for call in [&claude[0], &codex[0]] {
            let published = call.to_json();
            let cause = &published["diagnostics"][0]["cause"];
            assert!(
                boolean_causes().contains(&cause.as_str().unwrap_or("")),
                "{published}"
            );
            assert!(published["diagnostics"][0].get("template").is_none());
            // Char counts of the call may hold any digits: only the diagnostics are checked
            // for numbers.
            assert!(!published.to_string().contains("zebra"), "{published}");
            let text = published["diagnostics"].to_string();
            for secret in ["zebra", "z.cad", "17", "41", "23", "170", "bbox", "1", "3"] {
                assert!(!text.contains(secret), "{secret}: {text}");
            }
        }
    }
}

#[test]
fn trace_report_prints_the_boolean_cause() {
    let e = |op: &str, cause: &str| json!({"level": "error", "op": op, "cause": cause});
    let trace = json!({"sessions": [
        {"suite": "tasks", "unit": "cube", "backend": "cadai", "error": null, "calls": [
            d("cad eval", true, json!([e("-", "splits-part")])),
            d("cad eval", true, json!([e("-", "splits-part")])),
            d("cad eval", true, json!([e("+", "separate-solids")])),
            // An older trace line: no `cause`.
            d("cad eval", true, json!([{"level": "error", "op": "-"}])),
        ]},
    ]});
    let dir = std::env::temp_dir().join(format!("cadai-trace-boolean-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("trace.json");
    std::fs::write(&path, trace.to_string()).unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trace_report"))
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("error -/splits-part 2"), "{text}");
    assert!(text.contains("error +/separate-solids 1"), "{text}");
    assert!(text.contains("error - 1"), "{text}");
}

#[test]
fn boolean_cause_keys_are_documented() {
    let readme = include_str!("../../bench/README.md");
    for key in boolean_causes() {
        assert!(
            readme.contains(&format!("`{key}`")),
            "{key} not in bench/README.md"
        );
    }
    assert!(readme.contains("`separate-solids`"), "bench/README.md");
}

/// T201: agents often read `cad eval` output through `head -c` / `cut -c`; the head of a
/// fillet error must carry the cause, the radius note and the hint start.
const CUT: usize = 350;

/// The `cad: m.cad: <error>` line of a cadai error output.
fn error_line(output: &str) -> &str {
    output
        .lines()
        .find(|l| l.starts_with("cad: "))
        .expect("an error line")
}

/// Diagnostics without the `edges-fail-alone` class (T197, checked on its own).
fn op_and_cause(line: &str) -> Vec<Diagnostic> {
    cad_diagnostics(line)
        .into_iter()
        .map(|d| Diagnostic {
            edge_kinds: None,
            radius_ratio: None,
            ..d
        })
        .collect()
}

/// The first `n` chars of `s`.
fn head_chars(s: &str, n: usize) -> &str {
    s.char_indices().nth(n).map_or(s, |(i, _)| &s[..i])
}

/// The real error line of every cause case; the shallow kink only where OCCT fails on it.
fn cause_case_lines() -> Vec<(&'static str, String)> {
    CAUSE_CASES
        .iter()
        .filter(|(key, _)| !(*key == "shallow-kink" && kink_rounds()))
        .map(|(key, src)| {
            let output = cause_error(key, src);
            (*key, error_line(&output).to_owned())
        })
        .collect()
}

/// The largest-radius note of `with_largest_radius` in `line`: from its first words up to
/// the end of its sentence.
fn radius_note(line: &str) -> Option<&str> {
    let start = [
        "The largest radius that works here: R≈",
        "cadai could not find a radius that works here",
    ]
    .iter()
    .filter_map(|p| line.find(p))
    .min()?;
    let rest = &line[start..];
    Some(rest.find(". ").map_or(rest, |i| &rest[..=i]))
}

#[test]
fn fillet_error_cut_to_350_chars_keeps_the_cause_and_the_radius_note() {
    let mut wrong = Vec::new();
    for (key, line) in cause_case_lines() {
        let cut = head_chars(&line, CUT);
        let full = op_and_cause(&line);
        if op_and_cause(cut) != full {
            wrong.push(format!(
                "{key}: cut gives {:?}, full {full:?}:\n{line}",
                op_and_cause(cut)
            ));
        }
        if let Some(note) = radius_note(&line) {
            if !cut.contains(note) {
                wrong.push(format!(
                    "{key}: note {note:?} not in the first {CUT}:\n{line}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// T204: under CPU load the radius search stops at its time limit, and the note takes its
/// longer limit form. A search held to 1–3 fillet trials gives that form on every machine
/// (after 1 trial the search can neither finish nor reach its floor of size / 1024).
#[test]
fn radius_note_stays_in_the_first_350_chars_when_the_search_stops_at_its_limit() {
    let mut wrong = Vec::new();
    let mut notes = 0;
    for probes in 1..=3 {
        for (key, src) in CAUSE_CASES {
            if key == "shallow-kink" && kink_rounds() {
                continue;
            }
            let output = cad_lang::with_note_search_probes(probes, || cause_error(key, src));
            let line = error_line(&output);
            let cut = head_chars(line, CUT);
            let full = op_and_cause(line);
            if op_and_cause(cut) != full {
                wrong.push(format!(
                    "{key} ({probes} trials): cut gives {:?}, full {full:?}:\n{line}",
                    op_and_cause(cut)
                ));
            }
            let Some(note) = radius_note(line) else {
                continue;
            };
            notes += 1;
            // A limit form marks the radius as a lower bound (`or more`) or names the
            // search time (`... s`), in any wording.
            let limit_form = [" or more", " or a little more", " s)", " s "]
                .iter()
                .any(|w| note.contains(w));
            if probes == 1 && !limit_form {
                wrong.push(format!(
                    "{key} (1 trial): note {note:?} is not a limit form:\n{line}"
                ));
            }
            if !cut.contains(note) {
                wrong.push(format!(
                    "{key} ({probes} trials): note {note:?} not in the first {CUT}:\n{line}"
                ));
            }
        }
    }
    assert!(notes > 0, "no cause case gave a radius note");
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// Byte offsets of the edge and face lists (`3 edges [`, `1 face [`) in `line`, with their
/// item count.
fn item_lists(line: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for noun in [" edge [", " edges [", " face [", " faces ["] {
        let mut from = 0;
        while let Some(at) = line[from..].find(noun) {
            let at = from + at;
            let digits = line[..at]
                .rsplit(|c: char| !c.is_ascii_digit())
                .next()
                .unwrap_or("");
            if let Ok(n) = digits.parse::<usize>() {
                out.push((at - digits.len(), n));
            }
            from = at + noun.len();
        }
    }
    out.sort_unstable();
    out
}

/// Byte offsets of runs of more than 2 points (`<what> at (x, y, z), <what> at (...), ...`)
/// in `line`: consecutive ` at (` items joined by `, ` without a sentence end between them.
fn point_runs(line: &str) -> Vec<usize> {
    let mut points = Vec::new();
    let mut from = 0;
    while let Some(at) = line[from..].find(" at (") {
        let at = from + at;
        let end = line[at..].find(')').map_or(line.len(), |i| at + i + 1);
        points.push((at, end));
        from = end;
    }
    let mut runs = Vec::new();
    let mut start = 0;
    for i in 1..=points.len() {
        let joined = i < points.len() && {
            let gap = &line[points[i - 1].1..points[i].0];
            gap.starts_with(", ") && !gap.contains(". ") && !gap.contains(';') && gap.len() < 80
        };
        if !joined {
            if i - start > 2 {
                runs.push(points[start].0);
            }
            start = i;
        }
    }
    runs
}

/// The length of the shortest head of `line` that gives its full diagnostic: the end of the
/// cause phrase.
fn cause_end(line: &str) -> usize {
    let full = op_and_cause(line);
    line.char_indices()
        .map(|(i, _)| i)
        .chain([line.len()])
        .find(|&i| op_and_cause(&line[..i]) == full)
        .unwrap()
}

#[test]
fn fillet_error_lists_come_after_the_cause_and_long_ones_after_the_hint() {
    let mut wrong = Vec::new();
    for (key, line) in cause_case_lines() {
        let cause = cause_end(&line);
        let hint = line.find(" Hint: ").expect("a hint");
        for (at, n) in item_lists(&line) {
            if at < cause {
                wrong.push(format!(
                    "{key}: list at {at} before the cause (ends {cause})"
                ));
            }
            if n > 2 && at < hint {
                wrong.push(format!(
                    "{key}: list of {n} at {at} before the hint ({hint})"
                ));
            }
        }
        for at in point_runs(&line) {
            if at < hint {
                wrong.push(format!(
                    "{key}: point list at {at} before the hint ({hint})"
                ));
            }
        }
        if !wrong.is_empty() && wrong.last().unwrap().starts_with(key) {
            wrong.push(line.clone());
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The edge items (`line (length 20) at (10, 10, 12) tags s`) of `text`, sorted, and the
/// counts of its edge lists and of its `and N more` parts.
fn named_edges(text: &str) -> (Vec<String>, Vec<String>) {
    const KINDS: [&str; 5] = ["line", "circle", "ellipse", "spline", "other"];
    let mut items = Vec::new();
    for kind in KINDS {
        let pat = format!("{kind} (");
        let mut from = 0;
        while let Some(at) = text[from..].find(&pat) {
            let at = from + at;
            from = at + pat.len();
            if text[..at].ends_with(|c: char| c.is_ascii_alphanumeric()) {
                continue;
            }
            let rest = &text[at..];
            let Some(open) = rest.find(") at (") else {
                continue;
            };
            let Some(close) = rest[open + 6..].find(')') else {
                continue;
            };
            let mut end = open + 6 + close + 1;
            if let Some(tags) = rest[end..].strip_prefix(" tags ") {
                let stop = KINDS
                    .iter()
                    .filter_map(|k| tags.find(&format!(", {k} (")))
                    .chain(
                        ["]", ", and ", ". ", " and "]
                            .iter()
                            .filter_map(|s| tags.find(s)),
                    )
                    .min()
                    .unwrap_or(tags.len());
                end += " tags ".len() + stop;
            }
            items.push(rest[..end].to_owned());
        }
    }
    items.sort();
    let mut counts: Vec<String> = item_lists(text)
        .iter()
        .map(|(_, n)| format!("list {n}"))
        .collect();
    let mut from = 0;
    while let Some(at) = text[from..].find(" more") {
        let at = from + at;
        let n = text[..at].rsplit(' ').next().unwrap_or("");
        counts.push(format!("more {n}"));
        from = at + 1;
    }
    counts.sort();
    (items, counts)
}

/// Error lines of three cause cases, run with `cad eval m.cad` at 2bb2170 (before T201) on
/// the Homebrew OCCT: the edges they name.
const BEFORE_T201: [(&str, &str); 3] = [
    (
        "edges-fail-alone",
        "cad: m.cad: line 3, col 28: `fillet` in `r` failed on 4 edges. Tried alone and with the selected edges they meet, these fail with radius 3: 2 edges [line (length 20) at (10, 10, 12) tags s, line (length 20) at (10, 10, 10) tags base, s]. The other edges work alone. The largest radius that works here: R≈0.99. Hint: Leave the failing edges out (narrow the selector with `min_x=`... or `created_by=`), fillet the rest first, then the failing ones with a smaller radius.",
    ),
    (
        "overlapping-rounds",
        "cad: m.cad: line 2, col 11: `fillet` in `round` failed on 12 edges [line (length 10) at (0, 0, 5), line (length 10) at (0, 5, 10), line (length 10) at (0, 10, 5), line (length 10) at (0, 5, 0), line (length 10) at (10, 0, 5), line (length 10) at (10, 5, 10), and 6 more]: each edge works alone, but the edges line (length 10) at (0, 0, 5) and line (length 10) at (0, 10, 5) fail together: they are 10 apart on the face between them, and two rounds need 2 × radius = 12 there, so they overlap. The largest radius that works here: R≈4.9. Hint: Use a radius below 5 for these edges, or leave one of them out of the selection (narrow it with `min_x=`... or `created_by=`) and round it alone with a smaller radius, or not at all.",
    ),
    (
        "contact-at-earlier-round",
        "cad: m.cad: line 19, col 15: `fillet` in `result` failed on 24 edges [ellipse (length 9.9113) at (9.5723, 11.2153, 44.6272), ellipse (length 9.9113) at (9.5723, -11.2153, 44.6272), ellipse (length 9.9113) at (-9.5723, 11.2153, 44.6272), ellipse (length 9.9113) at (-9.5723, -11.2153, 44.6272), line (length 30.3675) at (11, 10.5238, 24.8255), ellipse (length 29.0162) at (18.5707, 11.5014, 52.8199), and 18 more]: the selected edges run into a tangent contact at (-5.6296, -11.9047, 64.3691), tangent contact at (5.6296, -11.9047, 64.3691), tangent contact at (-8.5053, -11.8374, 62.4424), tangent contact at (-5.6296, 11.9047, 64.3691), 4 more. There a face that `cc` made (a `fillet` before this one) ends tangent to the face next to it, and a fillet cannot end or pass there. The edges that cannot be rounded after it (they run into it, or meet those at a corner): 14 edges [ellipse (length 29.0162) at (18.5707, 11.5014, 52.8199) tags arms, side, line (length 30.5953) at (22.1368, 10.5238, 24.8255) tags arms, side, ellipse (length 29.0162) at (18.5707, -11.5014, 52.8199) tags arms, side, line (length 30.5953) at (22.1368, -10.5238, 24.8255) tags arms, side, ellipse (length 29.0162) at (-18.5707, 11.5014, 52.8199) tags arms, side, line (length 30.5953) at (-22.1368, 10.5238, 24.8255) tags arms, side, ellipse (length 29.0162) at (-18.5707, -11.5014, 52.8199) tags arms, side, line (length 30.5953) at (-22.1368, -10.5238, 24.8255) tags arms, side, line (length 22.1074) at (-24, 0, 40) tags arms, line (length 22.1074) at (24, 0, 40) tags arms, ellipse (length 15.4153) at (19.5184, 6.2915, 3.5007) tags arms, side, ellipse (length 15.4153) at (19.5184, -6.2915, 3.5007) tags arms, side, ellipse (length 15.4153) at (-19.5184, -6.2915, 3.5007) tags arms, side, ellipse (length 15.4153) at (-19.5184, 6.2915, 3.5007) tags arms, side]. cadai could not find a radius that works here (tried from 1 down to 0.0019). Hint: No radius helps here, and there is nothing to move by 0.001: the contact is the end of a face that `cc` made. Round those edges before `cc`: apply `fillet` to them on `cut`, the part `cc` changes (e.g. `o = (<those edges>).fillet(2)`, selected with `created_by=` and range keys), then `cc` on `o` instead. Keep the other 10 selected edges in a statement after `cc`.",
    ),
];

#[test]
fn fillet_error_names_the_same_edges_as_before() {
    let lines = cause_case_lines();
    for (key, before) in BEFORE_T201 {
        let (_, now) = lines.iter().find(|(k, _)| *k == key).unwrap();
        assert_eq!(named_edges(now), named_edges(before), "{key}:\n{now}");
    }
    // The edge class of the trace reads the moved list.
    let (_, now) = lines
        .iter()
        .find(|(k, _)| *k == "edges-fail-alone")
        .unwrap();
    let full = only_diagnostic(now);
    let before = only_diagnostic(BEFORE_T201[0].1);
    assert_eq!(full.edge_kinds, kinds(&["line"]), "{now}");
    assert_eq!(
        (full.edge_kinds, full.radius_ratio),
        (before.edge_kinds, before.radius_ratio),
        "{now}"
    );
}

/// T201 review: four ribs 2 × 20 × 2 on a base 60 × 20 × 10. The 8 upper rib edges share a
/// 2 wide top in pairs: two rounds fit only while 2r ≤ 2, so radius 3 fails on each of them
/// and the largest radius that works is 1 (analytic); ratio 1/3.
const FAIL_ALONE_RIBS: &str = "base = box(60, 20, 10)\n\
     rib = box(2, 20, 2).move(5, 0, 10)\n\
     s = base + rib.pattern_linear(X, 4, 10)\n\
     r = s.edges(\"|Y\", min_z=11).fillet(3)\n";

#[test]
fn fail_alone_class_reads_a_long_list_after_the_hint() {
    let output = cad_error(&cad_kernel::OcctKernel, FAIL_ALONE_RIBS);
    let line = error_line(&output);
    let hint = line.find(" Hint: ").expect("a hint");
    let list = line.find("8 edges [").expect("the 8 failing edges");
    assert!(list > hint, "the long list follows the hint: {line}");
    let got = only_diagnostic(&output);
    assert_eq!(got.cause.as_deref(), Some("edges-fail-alone"), "{line}");
    assert_eq!(got.edge_kinds, kinds(&["line"]), "{line}");
    assert_eq!(got.radius_ratio.as_deref(), Some("lt-0.5"), "{line}");
}

#[test]
fn trace_report_runs_on_the_published_traces() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../bench/results");
    let traces: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("trace-") && n.ends_with(".json"))
        })
        .collect();
    assert!(!traces.is_empty(), "no published trace in {dir}");
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_trace_report"))
        .args(&traces)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
}
