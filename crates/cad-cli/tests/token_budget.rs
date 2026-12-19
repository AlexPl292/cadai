//! T131: token budget of a cadai session start, and the language reference by topic.
//!
//! Token proxy: characters / 4 (the bench counts input tokens per API call, so text read at
//! the start is paid again on every later turn).
//!
//! Provenance of the budgets: measured by this file on the base commit 5794391 (Unicode
//! chars):
//! - tasks: session prompt 510 + `cad skills show cadai-modeling` 11050 = 11560 chars,
//!   2890 tokens (the prompt also sends the agent to `cad spec` 23809 and `cad help` 766:
//!   36135 chars, 9034 tokens);
//! - modelmania: prompt 689 + cadai-modeling 11050 + cadai-from-drawing 3750 = 15489 chars,
//!   3873 tokens (40064 chars, 10016 tokens with `cad spec` and `cad help`).
//!
//! Budget = 60 % of the prompt + skills size (40 % below it), over everything the prompt
//! sends the agent to read: tasks 1730 tokens, modelmania 2320 tokens.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn tokens(chars: usize) -> usize {
    chars.div_ceil(4)
}

/// The prompt that `scripts/bench-agent.sh` gives a cadai session of `suite`.
fn bench_prompt(suite: &str) -> String {
    let job = std::env::temp_dir().join(format!(
        "cadai-t131-{}-{suite}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    std::fs::create_dir_all(&job).unwrap();
    let out = job.with_extension("prompt");
    let o = Command::new("bash")
        .arg(root().join("scripts/bench-agent.sh"))
        .current_dir(&job)
        .env("BENCH_AGENT", "fake")
        .env("BENCH_SUITE", suite)
        .env("BENCH_BACKEND", "cadai")
        .env("FAKE_AGENT_PROMPT_OUT", &out)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", text(&o.stderr));
    std::fs::read_to_string(&out).unwrap_or_else(|e| panic!("prompt file: {e}"))
}

/// Every backticked `cad skills ...`, `cad spec ...` or `cad help` command in the prompt
/// without a placeholder (`<topic>`): the documents the agent is told to read.
fn doc_commands(prompt: &str) -> Vec<Vec<String>> {
    prompt
        .split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|c| {
            let words: Vec<String> = c.split_whitespace().map(str::to_string).collect();
            let doc = words.first().map(String::as_str) == Some("cad")
                && matches!(
                    words.get(1).map(String::as_str),
                    Some("skills" | "spec" | "help")
                )
                && !c.contains('<');
            doc.then_some(words[1..].to_vec())
        })
        .collect()
}

/// Size in chars of the prompt and of the output of every doc command it names.
fn start_size(suite: &str) -> (usize, Vec<String>) {
    let prompt = bench_prompt(suite);
    let mut size = prompt.chars().count();
    let mut read = Vec::new();
    for cmd in doc_commands(&prompt) {
        let args: Vec<&str> = cmd.iter().map(String::as_str).collect();
        let o = cad(&args);
        assert!(
            o.status.success(),
            "cad {}: {}",
            cmd.join(" "),
            text(&o.stderr)
        );
        let n = text(&o.stdout).chars().count();
        read.push(format!("cad {} ({} chars)", cmd.join(" "), n));
        size += n;
    }
    (size, read)
}

#[test]
fn task_session_start_fits_the_token_budget() {
    let (size, read) = start_size("tasks");
    assert!(
        tokens(size) <= 1730,
        "tasks session start is {} tokens (> 1730): prompt + {read:?}",
        tokens(size)
    );
}

#[test]
fn modelmania_session_start_fits_the_token_budget() {
    let (size, read) = start_size("modelmania");
    assert!(
        tokens(size) <= 2320,
        "modelmania session start is {} tokens (> 2320): prompt + {read:?}",
        tokens(size)
    );
}

#[test]
fn sessions_still_start_with_the_skills() {
    for suite in ["tasks", "modelmania"] {
        let cmds = doc_commands(&bench_prompt(suite));
        assert!(
            cmds.iter()
                .any(|c| c.join(" ") == "skills show cadai-modeling"),
            "{suite}: {cmds:?}"
        );
    }
    let cmds = doc_commands(&bench_prompt("modelmania"));
    assert!(
        cmds.iter()
            .any(|c| c.join(" ") == "skills show cadai-from-drawing"),
        "{cmds:?}"
    );
}

/// Built-in function names, from the hint of an unknown function.
fn functions() -> Vec<String> {
    let dir = std::env::temp_dir().join(format!("cadai-t131-fn-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let f = dir.join("m.cad");
    std::fs::write(&f, "result = nosuchfunction(1)\n").unwrap();
    let o = cad(&["eval", f.to_str().unwrap()]);
    let err = text(&o.stderr);
    let list = err
        .split("Known functions: ")
        .nth(1)
        .unwrap_or_else(|| panic!("no function list in {err}"));
    let list = list.trim().trim_end_matches('.');
    let names: Vec<String> = list.split(", ").map(str::to_string).collect();
    assert!(names.len() > 40, "{names:?}");
    names
}

#[test]
fn spec_topic_for_every_function_shows_its_definition_only() {
    let full = text(&cad(&["spec"]).stdout);
    for name in functions() {
        let o = cad(&["spec", &name]);
        assert!(o.status.success(), "cad spec {name}: {}", text(&o.stderr));
        let part = text(&o.stdout);
        assert!(
            part.contains(&format!("{name}(")),
            "cad spec {name}:\n{part}"
        );
        assert!(
            part.len() * 4 <= full.len(),
            "cad spec {name} is {} chars, over a quarter of the full reference ({})",
            part.len(),
            full.len()
        );
    }
}

#[test]
fn spec_topic_by_section_name() {
    for (topic, word, not) in [
        ("selectors", "created_by", "loft("),
        ("sweep", "path3d(", "hull("),
        ("edge-features", "chamfer(", "revolve("),
        ("profiles", "rect(", "sweep("),
    ] {
        let o = cad(&["spec", topic]);
        assert!(o.status.success(), "cad spec {topic}: {}", text(&o.stderr));
        let part = text(&o.stdout);
        assert!(
            part.contains(word),
            "cad spec {topic} lacks {word}:\n{part}"
        );
        assert!(!part.contains(not), "cad spec {topic} has {not}:\n{part}");
    }
}

#[test]
fn spec_unknown_topic_lists_the_topics() {
    let o = cad(&["spec", "nosuchtopic"]);
    assert!(!o.status.success(), "unknown topic must fail");
    let err = text(&o.stderr);
    for word in [
        "nosuchtopic",
        "selectors",
        "sweep",
        "edge-features",
        "cad spec",
    ] {
        assert!(err.contains(word), "error lacks {word}: {err}");
    }
    assert!(!err.contains("panicked"), "{err}");
}

/// Review check: a function listed on a section header line (`Numbers: sqrt(x), ...`)
/// gets that section, not the first section that mentions it.
#[test]
fn review_spec_topic_of_a_header_function_is_its_section() {
    for name in ["cos", "max", "sqrt"] {
        let o = cad(&["spec", name]);
        assert!(o.status.success(), "cad spec {name}: {}", text(&o.stderr));
        let part = text(&o.stdout);
        assert!(
            part.trim_start().starts_with("Numbers:"),
            "cad spec {name}:\n{part}"
        );
    }
}

/// Review check: an alias in brackets (`box(...) [cube, cuboid]`) finds the section of the
/// function it names.
#[test]
fn review_spec_topic_by_alias() {
    for (alias, word) in [
        ("cube", "box("),
        ("translate", "move("),
        ("cyl", "cylinder("),
    ] {
        let o = cad(&["spec", alias]);
        assert!(o.status.success(), "cad spec {alias}: {}", text(&o.stderr));
        let part = text(&o.stdout);
        assert!(
            part.contains(word),
            "cad spec {alias} lacks {word}:\n{part}"
        );
    }
}

/// Review check: an empty topic does not print an arbitrary section.
#[test]
fn review_spec_empty_topic_is_an_error() {
    let o = cad(&["spec", ""]);
    assert!(!o.status.success(), "empty topic: {}", text(&o.stdout));
    assert!(!text(&o.stderr).contains("panicked"));
}
