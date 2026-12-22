//! T048: `scripts/bench.sh` with the fake agent on a synthetic corpus in a temporary git repo.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use cad_evals::bench::{claude_usage, measure_cad};
use cad_kernel::testing::HANG_GUARD;
use serde_json::{json, Value};

const DATE: &str = "2099-01-01";

fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// A repo with one task and one complete ModelMania year.
/// Cube reference: 10 × 10 × 10 mm = 1000 mm³, six planes, corner at the origin.
/// ModelMania: density 1000 kg/m³ = 1e-3 g/mm³, so 1000 mm³ = 1 g and 2000 mm³ = 2 g.
fn fixture(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cadai-bench-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write("bench/tasks/order.txt", "cube\n");
    write(
        "bench/tasks/cube/prompt.md",
        "Make a 10 mm cube with one corner at the origin, along +X, +Y and +Z.\n",
    );
    write(
        "bench/tasks/cube/reference.json",
        r#"{"provenance":"10³ mm³, six planes","volume":1000,"bbox":{"min":[0,0,0],"max":[10,10,10]},"face_types":{"PLANE":6}}"#,
    );
    let year = json!({
        "year": 2099, "status": "complete",
        "units": {"length": "mm", "mass": "g"},
        "material": {"name": "test", "density": {"value": 1000, "unit": "kg/m^3"}},
        "sources": {"drawings": [{"phase": "both", "file": "drawing.pdf"}]},
        "answers": {
            "phase1": [{"quantity": "mass", "value": 1, "unit": "g"}],
            "phase2": [{"quantity": "mass", "value": 2, "unit": "g"}]
        }
    });
    write(
        "bench/modelmania/manifest.json",
        &json!({ "years": [year] }).to_string(),
    );
    write(
        "bench/modelmania/2099/task.md",
        "Phase 1: a 10 mm cube. Phase 2: make it 20 mm tall.\n",
    );
    write("bench/modelmania/data/2099/drawing.pdf", "%PDF-fake\n");
    // The fake build123d measurement echoes the `# measure:` line the fake agent writes.
    write(
        "measure.sh",
        "#!/bin/sh\nsed -n 's/^# measure: //p' \"$1\"\n",
    );
    Command::new("chmod")
        .args(["+x", root.join("measure.sh").to_str().unwrap()])
        .status()
        .unwrap();
    write("notes.txt", "tracked\n");
    // T150: every run rewrites the README benchmark block and commits it with the results.
    write(
        "README.md",
        &format!(
            "# fixture\n\n{}\nold\n{}\n",
            cad_evals::advantage::README_BEGIN,
            cad_evals::advantage::README_END
        ),
    );
    git(&root, &["init", "-q"]);
    git(&root, &["config", "user.email", "bench@example.com"]);
    git(&root, &["config", "user.name", "bench"]);
    // The host's global signing setting must not reach the throwaway repo.
    git(&root, &["config", "commit.gpgsign", "false"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    root
}

fn bench(root: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new("../scripts/bench.sh");
    command
        .args(args)
        .env("BENCH_ROOT", root)
        .env("BENCH_BIN", env!("CARGO_BIN_EXE_bench_run"))
        .env("BENCH_AGENT", "fake")
        .env("BENCH_DATE", DATE)
        .env("BENCH_MEASURE", root.join("measure.sh"));
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().unwrap()
}

fn read(path: PathBuf) -> Value {
    serde_json::from_slice(&fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display())))
        .unwrap()
}

fn last_line(out: &Output) -> String {
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines().last().unwrap_or_default().to_owned()
}

#[test]
fn full_run_publishes_and_commits_results_only() {
    let root = fixture("full");
    // An unrelated staged change must stay out of the results commit.
    fs::write(root.join("notes.txt"), "changed\n").unwrap();
    git(&root, &["add", "notes.txt"]);
    let out = bench(&root, &["--suite", "all"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        last_line(&out),
        "tasks cadai 1/1, build123d 1/1; modelmania phase1 1/1, phase2 1/1"
    );
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s"]).trim(),
        format!("chore(bench): all results {DATE}")
    );
    assert_eq!(
        git(&root, &["show", "--name-only", "--format=", "HEAD"]),
        format!(
            "README.md\nbench/results/{DATE}.json\nbench/results/advantage.json\nbench/results/advantage.md\nbench/results/modelmania-{DATE}.json\nbench/results/trace-{DATE}.json\n"
        )
    );
    // T148: one trace per session, in run order (tasks, then ModelMania years).
    let trace = read(root.join(format!("bench/results/trace-{DATE}.json")));
    let sessions: Vec<(&str, &str, &str)> = trace["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            assert!(s["error"].is_null(), "{s}");
            (
                s["suite"].as_str().unwrap(),
                s["unit"].as_str().unwrap(),
                s["backend"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        sessions,
        [
            ("tasks", "cube", "cadai"),
            ("tasks", "cube", "build123d"),
            ("modelmania", "2099", "cadai"),
            ("modelmania", "2099", "build123d"),
        ]
    );
    // The fake agent's calls: cadai reads the skill ("cad skills show cadai-modeling", 30
    // chars; output "skill text", 10), build123d runs "bench-python model.py" (21; "ok", 2);
    // both write one file. Codex logs have no per-call tokens. T174: the command's programs.
    // T181: the command exits 0 (`failed: false`); the cad call's output has no cadai
    // message (`diagnostics: []`), the build123d run did not fail (no diagnostics).
    let fake = |kind: &str, input: usize, output: usize, diagnostics: Option<Value>| {
        let mut command = json!({"kind": kind, "input_chars": input, "output_chars": output,
                                 "input_tokens": null, "programs": [kind], "failed": false});
        if let Some(diagnostics) = diagnostics {
            command["diagnostics"] = diagnostics;
        }
        json!([
            command,
            {"kind": "file_change", "input_chars": 0, "output_chars": 0, "input_tokens": null},
        ])
    };
    for s in trace["sessions"].as_array().unwrap() {
        let expected = if s["backend"] == "cadai" {
            fake("cad skills show", 30, 10, Some(json!([])))
        } else {
            fake("bench-python", 21, 2, None)
        };
        assert_eq!(s["calls"], expected, "{s}");
    }
    // No command text, prompt or model source in the trace.
    let text = fs::read_to_string(root.join(format!("bench/results/trace-{DATE}.json"))).unwrap();
    for secret in ["cadai-modeling", "model.py", "Make a 10 mm", "box(", "Box("] {
        assert!(!text.contains(secret), "{secret}: {text}");
    }
    // T130: the regenerated report pairs the cube task and the 2099 year of this run.
    let advantage = read(root.join("bench/results/advantage.json"));
    assert_eq!(advantage["runs"], json!([DATE]));
    assert_eq!(advantage["skipped"], json!([]));
    let units: Vec<&str> = advantage["units"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["unit"].as_str().unwrap())
        .collect();
    assert_eq!(units, ["2099 phase1", "2099 phase2", "cube"]);
    assert_eq!(
        git(&root, &["diff", "--cached", "--name-only"]),
        "notes.txt\n"
    );

    // Tasks: one row per job in corpus order, every scored metric and the session data.
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (row, backend) in rows.iter().zip(["cadai", "build123d"]) {
        assert_eq!(row["task"], "cube");
        assert_eq!(row["backend"], backend);
        for flag in ["valid", "volume", "bbox", "face_types"] {
            assert_eq!(row[flag], true, "{backend} {flag}: {row}");
        }
        // The fake agent emits one Codex turn with 100 input and 20 output tokens.
        assert_eq!(row["turns"], 1);
        assert_eq!(row["input_tokens"], 100);
        assert_eq!(row["output_tokens"], 20);
        // T147: the fake session runs one command and one file change.
        assert_eq!(row["tool_calls"], 2);
        assert!(row["wall_ms"].is_u64());
        assert!(row["error"].is_null(), "{row}");
        // Isolation: the fake agent writes the job directory and its file list into the source.
        let source = row["source"].as_str().unwrap();
        assert!(source.contains("prompt.md"), "{source}");
        for hidden in ["reference.json", "order.txt", "expected.json", "notes.txt"] {
            assert!(!source.contains(hidden), "{hidden} reachable: {source}");
        }
        assert!(!source.contains(root.to_str().unwrap()), "{source}");
    }

    // ModelMania: both backends, one session per year, both phases.
    let mania = read(root.join(format!("bench/results/modelmania-{DATE}.json")));
    for backend in ["cadai", "build123d"] {
        let side = &mania[backend];
        assert_eq!(
            side["summary"], "phase1 1/1, phase2 1/1",
            "{backend}: {side}"
        );
        let year = &side["years"]["2099"];
        assert_eq!(year["passed"], json!([true, true]));
        let report = &year["report"];
        assert_eq!(report["turns"], 1);
        assert_eq!(report["tokens"], 120);
        // T130: the input/output split for the advantage report.
        assert_eq!(report["input_tokens"], 100);
        assert_eq!(report["output_tokens"], 20);
        assert_eq!(report["tool_calls"], 2);
        for (phase, mass) in [("phase1", 1.0), ("phase2", 2.0)] {
            assert_eq!(report[phase]["valid"], true);
            let measured = report[phase]["mass_g"].as_f64().unwrap();
            assert!(
                (measured - mass).abs() < 1e-9,
                "{backend} {phase}: {measured}"
            );
            let source = report[phase]["source"].as_str().unwrap();
            assert!(
                source.contains("task.md") && source.contains("drawing.pdf"),
                "{source}"
            );
            assert!(!source.contains("manifest.json"), "{source}");
        }
    }

    // A second run on the same day keeps the published results and makes no commit.
    let head = git(&root, &["rev-parse", "HEAD"]);
    let again = bench(&root, &["--suite", "all"], &[]);
    assert!(again.status.success(), "{again:?}");
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn phase1_only_year_runs_and_scores_phase1() {
    // T049: year 2098 has only a Phase 1 answer. Density 1000 kg/m³ = 1e-3 g/mm³, so the fake
    // agent's 10 mm cube (1000 mm³) is 1 g. The complete year 2099 keeps both phases.
    let root = fixture("phase1");
    let path = root.join("bench/modelmania/manifest.json");
    let mut manifest = read(path.clone());
    let mut year = manifest["years"][0].clone();
    year["year"] = json!(2098);
    year["status"] = json!("partial");
    year["benchmark_ready"] = json!({"phase1": true, "phase2": false});
    year["answers"]["phase2"] = json!([]);
    manifest["years"].as_array_mut().unwrap().insert(0, year);
    fs::write(&path, manifest.to_string()).unwrap();
    fs::create_dir_all(root.join("bench/modelmania/2098")).unwrap();
    fs::write(
        root.join("bench/modelmania/2098/task.md"),
        "Phase 1: a 10 mm cube. No Phase 2.\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("bench/modelmania/data/2098")).unwrap();
    fs::write(
        root.join("bench/modelmania/data/2098/drawing.pdf"),
        "%PDF\n",
    )
    .unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "phase1 year"]);

    let out = bench(&root, &["--suite", "modelmania"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "modelmania phase1 2/2, phase2 1/1");
    let mania = read(root.join(format!("bench/results/modelmania-{DATE}.json")));
    for backend in ["cadai", "build123d"] {
        let side = &mania[backend];
        assert_eq!(
            side["summary"], "phase1 2/2, phase2 1/1",
            "{backend}: {side}"
        );
        assert_eq!(side["years"]["2099"]["passed"], json!([true, true]));
        let year = &side["years"]["2098"];
        assert_eq!(year["passed"], json!([true, null]), "{backend}: {year}");
        let measured = year["report"]["phase1"]["mass_g"].as_f64().unwrap();
        assert!((measured - 1.0).abs() < 1e-9, "{backend}: {measured}");
        assert!(year["report"]["error"].is_null(), "{backend}: {year}");
        // The fake agent writes phase2 anyway; an unscored phase is not measured.
        assert!(year["report"]["phase2"].is_null(), "{backend}: {year}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn timeout_kills_the_agent_and_records_the_failure() {
    let root = fixture("timeout");
    // The agent sleeps longer than the hang guard: a run that waits for it does not return.
    let (tx, rx) = std::sync::mpsc::channel();
    let at = root.clone();
    std::thread::spawn(move || {
        let sleep = (2 * HANG_GUARD).as_secs().to_string();
        let _ = tx.send(bench(
            &at,
            &["--suite", "all"],
            &[("BENCH_TIMEOUT", "1"), ("FAKE_AGENT_SLEEP", &sleep)],
        ));
    });
    let out = rx.recv_timeout(HANG_GUARD).expect("no timeout");
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        last_line(&out),
        "tasks cadai 0/1, build123d 0/1; modelmania phase1 0/1, phase2 0/1"
    );
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    for row in rows.as_array().unwrap() {
        for flag in ["valid", "volume", "bbox", "face_types"] {
            assert_eq!(row[flag], false, "{row}");
        }
        assert!(row["error"].as_str().unwrap().contains("timeout"), "{row}");
        // T147: no usage recorded, so no tool call count.
        assert_eq!(row.get("tool_calls"), Some(&Value::Null), "{row}");
    }
    let mania = read(root.join(format!("bench/results/modelmania-{DATE}.json")));
    for backend in ["cadai", "build123d"] {
        let year = &mania[backend]["years"]["2099"];
        assert_eq!(year["passed"], json!([false, false]), "{year}");
        let error = year["report"]["error"].as_str().unwrap_or_default();
        assert!(error.contains("timeout"), "{year}");
        assert_eq!(
            year["report"].get("tool_calls"),
            Some(&Value::Null),
            "{year}"
        );
    }
    assert_eq!(
        git(&root, &["log", "-1", "--format=%s"]).trim(),
        format!("chore(bench): all results {DATE}")
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn limit_rotates_pairs_and_publishes_each_run() {
    // Autopilot always passes --limit, so limited runs must publish and commit.
    // --limit caps the sessions of the whole run; one unit is a task or a ModelMania year
    // with both backends (2 sessions). The fixture has two units: cube, then 2099.
    let root = fixture("limit");
    let head = git(&root, &["rev-parse", "HEAD"]);
    let out = bench(&root, &["--suite", "all", "--limit", "1"], &[]);
    assert!(
        !out.status.success(),
        "a limit below one pair must fail: {out:?}"
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("--limit"));
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);

    let run = |date: &str| {
        let out = bench(
            &root,
            &["--suite", "all", "--limit", "3"],
            &[("BENCH_DATE", date)],
        );
        assert!(out.status.success(), "{out:?}");
        last_line(&out)
    };
    let files = || git(&root, &["show", "--name-only", "--format=", "HEAD"]);
    assert_eq!(
        run("2099-01-01"),
        "tasks cadai 1/1, build123d 1/1; modelmania phase1 0/0, phase2 0/0"
    );
    // T130: every run also regenerates the advantage report.
    assert_eq!(
        files(),
        "README.md\nbench/results/2099-01-01.json\nbench/results/advantage.json\nbench/results/advantage.md\nbench/results/cursor.json\nbench/results/trace-2099-01-01.json\n"
    );
    assert_eq!(
        read(root.join("bench/results/2099-01-01.json"))
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        run("2099-01-02"),
        "tasks cadai 0/0, build123d 0/0; modelmania phase1 1/1, phase2 1/1"
    );
    assert_eq!(
        files(),
        "README.md\nbench/results/advantage.json\nbench/results/advantage.md\nbench/results/cursor.json\nbench/results/modelmania-2099-01-02.json\nbench/results/trace-2099-01-02.json\n"
    );
    let mania = read(root.join("bench/results/modelmania-2099-01-02.json"));
    assert_eq!(mania["build123d"]["summary"], "phase1 1/1, phase2 1/1");
    // The cursor wraps around to the first unit.
    assert_eq!(
        run("2099-01-03"),
        "tasks cadai 1/1, build123d 1/1; modelmania phase1 0/0, phase2 0/0"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn hand_edit_of_the_readme_stays_out_of_the_results_commit() {
    // T150 review: a run must not commit an uncommitted README edit as bench results.
    let root = fixture("readme-edit");
    let readme = root.join("README.md");
    let edited = fs::read_to_string(&readme).unwrap() + "\nhand edit\n";
    fs::write(&readme, &edited).unwrap();
    let out = bench(&root, &["--suite", "tasks"], &[]);
    assert!(out.status.success(), "{out:?}");
    let files = git(&root, &["show", "--name-only", "--format=", "HEAD"]);
    assert!(files.contains("bench/results/advantage.json"), "{files}");
    assert!(!files.contains("README.md"), "{files}");
    assert!(
        fs::read_to_string(&readme).unwrap().contains("hand edit"),
        "the hand edit is lost"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn rerun_does_not_count_a_session_twice() {
    // Review: a failed run can leave a trace without its result file; the rerun of the same
    // date runs the same sessions again. The trace keeps one entry per (suite, unit, backend).
    let root = fixture("trace-rerun");
    let stale = json!({"sessions": [
        {"suite": "tasks", "unit": "cube", "backend": "cadai", "calls": [], "error": null},
        {"suite": "modelmania", "unit": "2099", "backend": "cadai", "calls": [], "error": null},
    ]});
    let path = root.join(format!("bench/results/trace-{DATE}.json"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, stale.to_string()).unwrap();
    let out = bench(&root, &["--suite", "tasks"], &[]);
    assert!(out.status.success(), "{out:?}");
    let trace = read(path);
    let sessions = trace["sessions"].as_array().unwrap();
    let units: Vec<String> = sessions
        .iter()
        .map(|s| format!("{} {} {}", s["suite"], s["unit"], s["backend"]))
        .collect();
    assert_eq!(units.len(), 3, "{units:?}");
    for unit in [
        r#""tasks" "cube" "cadai""#,
        r#""tasks" "cube" "build123d""#,
        r#""modelmania" "2099" "cadai""#,
    ] {
        assert_eq!(units.iter().filter(|u| *u == unit).count(), 1, "{units:?}");
    }
    // The cube cadai entry is the fresh session (the fake agent's two calls).
    let cube = sessions
        .iter()
        .find(|s| s["unit"] == "cube" && s["backend"] == "cadai")
        .unwrap();
    assert_eq!(cube["calls"].as_array().unwrap().len(), 2, "{cube}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn trace_of_a_date_collects_both_suite_runs() {
    // T148: result files are per suite, the trace is per date; a second suite run of the same
    // date appends its sessions.
    let root = fixture("trace-merge");
    for suite in ["tasks", "modelmania"] {
        let out = bench(&root, &["--suite", suite], &[]);
        assert!(out.status.success(), "{out:?}");
    }
    let trace = read(root.join(format!("bench/results/trace-{DATE}.json")));
    let units: Vec<String> = trace["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| format!("{} {} {}", s["suite"], s["unit"], s["backend"]))
        .collect();
    assert_eq!(
        units,
        [
            r#""tasks" "cube" "cadai""#,
            r#""tasks" "cube" "build123d""#,
            r#""modelmania" "2099" "cadai""#,
            r#""modelmania" "2099" "build123d""#,
        ]
    );
    fs::remove_dir_all(root).unwrap();
}

/// T153: one tasks run with the fake agent's Codex rollout (`FAKE_AGENT_ROLLOUT`) in a temp
/// `CODEX_HOME`. Returns the trace sessions, the task rows and the summary line.
fn rollout_run(name: &str, rollout: &str) -> (Vec<Value>, Vec<Value>, String) {
    let root = fixture(name);
    let home = root.join("codex-home");
    let out = bench(
        &root,
        &["--suite", "tasks"],
        &[
            ("FAKE_AGENT_ROLLOUT", rollout),
            ("CODEX_HOME", home.to_str().unwrap()),
        ],
    );
    assert!(out.status.success(), "{out:?}");
    let trace = read(root.join(format!("bench/results/trace-{DATE}.json")));
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    let text = fs::read_to_string(root.join(format!("bench/results/trace-{DATE}.json"))).unwrap();
    // The published trace names no host path.
    assert!(!text.contains(home.to_str().unwrap()), "{text}");
    fs::remove_dir_all(root).unwrap();
    (
        trace["sessions"].as_array().unwrap().clone(),
        rows.as_array().unwrap().clone(),
        last_line(&out),
    )
}

#[test]
fn codex_rollout_fills_trace_tokens() {
    let (sessions, rows, summary) = rollout_run("rollout-full", "full");
    assert_eq!(summary, "tasks cadai 1/1, build123d 1/1");
    assert_eq!(sessions.len(), 2);
    for (session, row) in sessions.iter().zip(&rows) {
        assert!(session["error"].is_null(), "{session}");
        // Fake rollout totals 30, 65, 100: the command (before 30) → 65, the file change
        // (before 65) → 100.
        let tokens: Vec<&Value> = session["calls"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| &c["input_tokens"])
            .collect();
        assert_eq!(tokens, [&json!(65), &json!(100)], "{session}");
        // The complete rollout ends at the row's session input.
        assert_eq!(row["input_tokens"], 100, "{row}");
        assert_eq!(tokens.last().copied(), Some(&row["input_tokens"]));
    }
}

#[test]
fn codex_rollout_missing_or_short_keeps_tokens_null() {
    for (rollout, words) in [
        ("none", ["no rollout", "fake-tasks-"]),
        ("short", ["1 calls in the rollout", "2 completed calls"]),
    ] {
        let (sessions, rows, summary) = rollout_run(&format!("rollout-{rollout}"), rollout);
        // The run does not fail, and the rows keep their usage.
        assert_eq!(summary, "tasks cadai 1/1, build123d 1/1", "{rollout}");
        for row in &rows {
            assert_eq!(row["input_tokens"], 100, "{row}");
        }
        assert_eq!(sessions.len(), 2);
        for session in &sessions {
            let error = session["error"].as_str().unwrap_or_default();
            for word in words {
                assert!(error.contains(word), "{rollout} {word}: {session}");
            }
            let calls = session["calls"].as_array().unwrap();
            assert_eq!(calls.len(), 2, "{session}");
            assert!(
                calls.iter().all(|c| c["input_tokens"].is_null()),
                "{session}"
            );
        }
    }
}

#[test]
fn measurement_cannot_link_to_a_reference() {
    // FAKE_AGENT_MEASURE replaces the fake build123d measurement. A measurement that links to
    // the trusted reference must not score as that reference.
    let root = fixture("link");
    let reference = root.join("bench/tasks/cube/reference.json");
    let link = format!(
        r#"{{"oracle":"{}","is_valid":true,"solids":1}}"#,
        reference.display()
    );
    let out = bench(
        &root,
        &["--suite", "tasks"],
        &[("FAKE_AGENT_MEASURE", &link)],
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "tasks cadai 1/1, build123d 0/1");
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    assert_eq!(rows[1]["volume"], false, "{}", rows[1]);
    assert!(rows[1]["error"].is_string(), "{}", rows[1]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_run_keeps_the_cursor() {
    // Without the drawing the ModelMania data fails. The tasks of the run still publish,
    // but the cursor does not move, so the next run starts at the same units.
    let root = fixture("cursor");
    fs::remove_file(root.join("bench/modelmania/data/2099/drawing.pdf")).unwrap();
    let out = bench(&root, &["--suite", "all", "--limit", "2"], &[]);
    assert!(!out.status.success(), "{out:?}");
    assert!(root.join(format!("bench/results/{DATE}.json")).exists());
    assert!(!root.join("bench/results/cursor.json").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn speaker_mount_is_scored_from_its_stl_outputs() {
    // T012: the prompt names the six STL outputs of the real reference; the fake agent writes a
    // 10 mm cube STL for each name it finds in the prompt. A cube is a valid closed solid, but
    // its 1 cm³ volume, its box and its missing tilted face match nothing in the reference.
    let root = fixture("mount");
    let task = root.join("bench/tasks/speaker-wall-mount");
    fs::create_dir_all(&task).unwrap();
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bench/tasks/speaker-wall-mount");
    for file in ["prompt.md", "reference.json"] {
        fs::copy(real.join(file), task.join(file)).unwrap();
    }
    fs::write(root.join("bench/tasks/order.txt"), "speaker-wall-mount\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "mount"]);

    let out = bench(&root, &["--suite", "tasks"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "tasks cadai 0/1, build123d 0/1");
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    for (row, backend) in rows.as_array().unwrap().iter().zip(["cadai", "build123d"]) {
        assert_eq!(row["task"], "speaker-wall-mount");
        assert_eq!(row["backend"], backend);
        assert_eq!(row["valid"], true, "{row}");
        for flag in ["volume", "bbox", "orientation"] {
            assert_eq!(row[flag], false, "{flag}: {row}");
        }
        assert!(row["face_types"].is_null(), "{row}");
        let outputs = row["outputs"].as_array().expect("per-output details");
        assert_eq!(outputs.len(), 6, "{row}");
        let error = row["error"].as_str().unwrap_or_default();
        assert!(!error.contains("invalid or missing volume"), "{error}");
        assert_eq!(row["turns"], 1);
        assert_eq!(row["tool_calls"], 2);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn countersunk_bracket_runs_in_pairs() {
    // T152: the real task and its oracle measurement in the fixture repo. The fake agent's
    // 10 mm cube is a valid solid, but its volume, box and surfaces match nothing in the
    // bracket reference (21 915.8 mm³, 60 × 40 × 60, cones from the countersinks).
    let root = fixture("countersunk");
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for file in [
        "bench/tasks/l_bracket_countersunk/prompt.md",
        "bench/tasks/l_bracket_countersunk/reference.json",
        "evals/parts/l_bracket_countersunk/expected.json",
        "evals/parts/l_bracket_countersunk/oracle.py",
    ] {
        let target = root.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(real.join(file), target).unwrap();
    }
    fs::write(
        root.join("bench/tasks/order.txt"),
        "l_bracket_countersunk\n",
    )
    .unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "bracket"]);

    let out = bench(&root, &["--suite", "tasks"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "tasks cadai 0/1, build123d 0/1");
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (row, backend) in rows.iter().zip(["cadai", "build123d"]) {
        assert_eq!(row["task"], "l_bracket_countersunk");
        assert_eq!(row["backend"], backend);
        assert_eq!(row["valid"], true, "{row}");
        for flag in ["volume", "bbox", "face_types"] {
            assert_eq!(row[flag], false, "{flag}: {row}");
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn hose_adapter_runs_in_pairs() {
    // T155: the real task and its oracle measurement (T141: in the golden part directory) in
    // the fixture repo. The fake agent's 10 mm cube is a valid solid, but matches nothing in
    // the adapter reference (34.6 × 30 × 45, B-spline flanks).
    let root = fixture("hose");
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for file in [
        "bench/tasks/hose_adapter_m24/prompt.md",
        "bench/tasks/hose_adapter_m24/reference.json",
        "evals/parts/hose_adapter_m24/expected.json",
        "evals/parts/hose_adapter_m24/oracle.py",
        "evals/parts/hose_adapter_m24/start_angles.json",
    ] {
        let target = root.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(real.join(file), target).unwrap();
    }
    fs::write(root.join("bench/tasks/order.txt"), "hose_adapter_m24\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "hose"]);

    let out = bench(&root, &["--suite", "tasks"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "tasks cadai 0/1, build123d 0/1");
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (row, backend) in rows.iter().zip(["cadai", "build123d"]) {
        assert_eq!(row["task"], "hose_adapter_m24");
        assert_eq!(row["backend"], backend);
        assert_eq!(row["valid"], true, "{row}");
        for flag in ["volume", "bbox", "face_types"] {
            assert_eq!(row[flag], false, "{flag}: {row}");
        }
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn snapfit_box_runs_in_pairs() {
    // T154: the real two-part task and its oracle measurements in the fixture repo. The fake
    // agent's 10 mm cubes are valid solids, but match neither the box (54.8 × 30.8 × 25) nor
    // the lid (54.8 × 30.8 × 6).
    let root = fixture("snapfit");
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for file in [
        "bench/tasks/snapfit_box/prompt.md",
        "bench/tasks/snapfit_box/reference.json",
        "evals/parts/snapfit_box/expected.json",
        "evals/parts/snapfit_box/oracle.py",
        "evals/parts/snapfit_lid/expected.json",
        "evals/parts/snapfit_lid/oracle.py",
    ] {
        let target = root.join(file);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::copy(real.join(file), target).unwrap();
    }
    fs::write(root.join("bench/tasks/order.txt"), "snapfit_box\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "snapfit"]);

    let out = bench(&root, &["--suite", "tasks"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "tasks cadai 0/1, build123d 0/1");
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (row, backend) in rows.iter().zip(["cadai", "build123d"]) {
        assert_eq!(row["task"], "snapfit_box");
        assert_eq!(row["backend"], backend);
        assert_eq!(row["valid"], true, "{row}");
        for flag in ["volume", "bbox", "face_types"] {
            assert_eq!(row[flag], false, "{flag}: {row}");
        }
        let parts = row["parts"].as_array().expect("per-part scores");
        let names: Vec<_> = parts.iter().map(|p| p["name"].clone()).collect();
        assert_eq!(names, [json!("box"), json!("lid")], "{row}");
        for part in parts {
            assert_eq!(part["valid"], true, "{part}");
            assert_eq!(part["volume"], false, "{part}");
        }
        assert!(row["error"].is_null(), "{row}");
    }
    fs::remove_dir_all(root).unwrap();
}

/// A repo whose only task has the parts `a` (the 10 mm cube) and `b` (10 × 10 × `b_height`).
fn parts_fixture(name: &str, b_height: u32) -> PathBuf {
    let root = fixture(name);
    let task = root.join("bench/tasks/pair");
    fs::create_dir_all(&task).unwrap();
    fs::write(
        task.join("prompt.md"),
        "Make two parts: a, a 10 mm cube, and b, a 10 mm square block, both from the origin.\n",
    )
    .unwrap();
    fs::write(
        task.join("reference.json"),
        r#"{"parts":[{"name":"a","oracle":"a.json"},{"name":"b","oracle":"b.json"}]}"#,
    )
    .unwrap();
    // Analytic: 10 × 10 × h mm³, six planes, corner at the origin.
    for (file, h) in [("a.json", 10), ("b.json", b_height)] {
        fs::write(
            task.join(file),
            json!({"volume": 100 * h, "bbox": {"min": [0, 0, 0], "max": [10, 10, h]},
                   "face_types": {"PLANE": 6}})
            .to_string(),
        )
        .unwrap();
    }
    fs::write(root.join("bench/tasks/order.txt"), "pair\n").unwrap();
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "pair"]);
    root
}

#[test]
fn every_part_file_is_named_and_scored() {
    let root = parts_fixture("parts-pass", 10);
    let prompt = root.join("prompt.txt");
    let out = bench(
        &root,
        &["--suite", "tasks"],
        &[("FAKE_AGENT_PROMPT_OUT", prompt.to_str().unwrap())],
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "tasks cadai 1/1, build123d 1/1");
    // The last session is build123d: one script per part.
    let text = fs::read_to_string(&prompt).unwrap();
    assert!(text.contains("a.py") && text.contains("b.py"), "{text}");
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    for (row, ext) in rows.as_array().unwrap().iter().zip(["cad", "py"]) {
        for flag in ["valid", "volume", "bbox", "face_types"] {
            assert_eq!(row[flag], true, "{flag}: {row}");
        }
        let source = row["source"].as_str().unwrap();
        assert!(
            source.contains(&format!("a.{ext}")) && source.contains(&format!("b.{ext}")),
            "{source}"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn one_wrong_part_fails_the_row() {
    // Part b expects a 20 mm tall block; the fake agent writes a 10 mm cube for it.
    let root = parts_fixture("parts-wrong", 20);
    let out = bench(&root, &["--suite", "tasks"], &[]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "tasks cadai 0/1, build123d 0/1");
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    for row in rows.as_array().unwrap() {
        assert_eq!(row["valid"], true, "{row}");
        assert_eq!(row["volume"], false, "{row}");
        assert_eq!(row["bbox"], false, "{row}");
        assert_eq!(row["face_types"], true, "{row}");
        let parts = row["parts"].as_array().unwrap();
        assert_eq!(parts[0]["volume"], true, "{row}");
        assert_eq!(parts[0]["bbox"], true, "{row}");
        assert_eq!(parts[1]["volume"], false, "{row}");
        assert_eq!(parts[1]["bbox"], false, "{row}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_missing_part_file_is_an_error() {
    let root = parts_fixture("parts-missing", 10);
    let out = bench(&root, &["--suite", "tasks"], &[("FAKE_AGENT_SKIP", "b")]);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "tasks cadai 0/1, build123d 0/1");
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    for (row, ext) in rows.as_array().unwrap().iter().zip(["cad", "py"]) {
        assert_eq!(row["valid"], false, "{row}");
        let error = row["error"].as_str().unwrap();
        assert!(
            error.contains(&format!("agent wrote no b.{ext}")),
            "{error}"
        );
        let parts = row["parts"].as_array().unwrap();
        assert_eq!(parts[0]["volume"], true, "{row}");
        assert_eq!(parts[1]["valid"], false, "{row}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn build123d_result_must_be_one_solid() {
    // FAKE_AGENT_SOLIDS sets the solid count in the fake build123d measurement;
    // `none` leaves the count out. Volume, bbox and faces still match the cube.
    let root = fixture("solids");
    for (date, solids) in [("2099-01-01", "2"), ("2099-01-02", "none")] {
        let out = bench(
            &root,
            &["--suite", "tasks"],
            &[("BENCH_DATE", date), ("FAKE_AGENT_SOLIDS", solids)],
        );
        assert!(out.status.success(), "{out:?}");
        assert_eq!(
            last_line(&out),
            "tasks cadai 1/1, build123d 0/1",
            "{solids}"
        );
        let rows = read(root.join(format!("bench/results/{date}.json")));
        assert_eq!(rows[1]["backend"], "build123d");
        assert_eq!(rows[1]["valid"], false, "{solids}: {}", rows[1]);
        assert_eq!(rows[1]["volume"], true);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_arguments_fail_with_usage() {
    let root = fixture("usage");
    let out = bench(&root, &["--suite", "everything"], &[]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("--suite"));
    let out = bench(&root, &["--suite", "tasks"], &[("BENCH_AGENT", "gpt")]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("BENCH_AGENT"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn measures_a_cadai_model() {
    let dir = std::env::temp_dir().join(format!("cadai-measure-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let model = dir.join("model.cad");
    // 30 × 20 × 10 box, corner at the origin: 6000 mm³, six planes.
    fs::write(&model, "result = box(30, 20, 10)\n").unwrap();
    let m = measure_cad(&model).unwrap();
    assert!((m["volume"].as_f64().unwrap() - 6000.0).abs() < 1e-6, "{m}");
    for (corner, want) in [("min", [0.0, 0.0, 0.0]), ("max", [30.0, 20.0, 10.0])] {
        for (axis, value) in want.iter().enumerate() {
            let got = m["bbox"][corner][axis].as_f64().unwrap();
            assert!((got - value).abs() <= 1e-5, "bbox.{corner}[{axis}]: {m}");
        }
    }
    assert_eq!(m["face_types"], json!({"PLANE": 6}));
    assert_eq!(m["is_valid"], true);
    fs::write(&model, "result = box(1, 2)\n").unwrap();
    assert!(measure_cad(&model).unwrap_err().contains("model.cad:1:"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn claude_stream_usage() {
    let events = r#"{"type":"system","subtype":"init"}
{"type":"assistant","message":{"usage":{"input_tokens":5,"output_tokens":1}}}
{"type":"result","subtype":"success","num_turns":3,"usage":{"input_tokens":10,"cache_creation_input_tokens":200,"cache_read_input_tokens":3000,"output_tokens":50}}"#;
    let usage = claude_usage(events).unwrap();
    assert_eq!((usage.turns, usage.input, usage.output), (3, 3210, 50));
    let truncated = events.lines().take(2).collect::<Vec<_>>().join("\n");
    assert!(claude_usage(&truncated).unwrap_err().contains("result"));
    assert!(claude_usage("{not json").unwrap_err().contains("line 1"));
}

/// T160: tool dirs outside the fixture repo. `cadai/cad` stands for cadai's CLI
/// (`BENCH_CADAI_BIN`), `t2c/bin/cad` for text-to-cad's (`BENCH_T2C_HOME`, with its
/// `version` file), and `mixed/` holds a third `cad` beside another program, as
/// `~/.local/bin` holds text-to-cad's `cad` beside `claude` and `uv`.
struct Tools {
    dir: PathBuf,
}

impl Tools {
    fn new(name: &str) -> Tools {
        let dir =
            std::env::temp_dir().join(format!("cadai-bench-tools-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        for program in [
            "cadai/cad",
            "t2c/bin/cad",
            "mixed/cad",
            "mixed/fake-agent-tool",
        ] {
            let path = dir.join(program);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
            Command::new("chmod")
                .args(["+x", path.to_str().unwrap()])
                .status()
                .unwrap();
        }
        fs::write(dir.join("t2c/version"), "cad 9.9.9, plugin abc123\n").unwrap();
        Tools { dir }
    }

    fn path(&self, sub: &str) -> String {
        self.dir.join(sub).to_str().unwrap().to_owned()
    }

    /// The environment of a three-backend run: the mixed dir first on the inherited PATH.
    fn env(&self) -> Vec<(&'static str, String)> {
        vec![
            ("BENCH_CADAI_BIN", self.path("cadai")),
            ("BENCH_T2C_HOME", self.path("t2c")),
            ("FAKE_AGENT_TOOL", "fake-agent-tool".into()),
            (
                "PATH",
                format!("{}:{}", self.path("mixed"), std::env::var("PATH").unwrap()),
            ),
        ]
    }
}

impl Drop for Tools {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

const THREE: &str = "cadai,build123d,text-to-cad";

fn bench_with(root: &Path, args: &[&str], env: &[(&str, String)]) -> Output {
    let env: Vec<(&str, &str)> = env.iter().map(|(k, v)| (*k, v.as_str())).collect();
    bench(root, args, &env)
}

/// The value of the `# <key>: ` line in a fake-agent source.
fn source_line<'a>(source: &'a str, key: &str) -> &'a str {
    let prefix = format!("# {key}: ");
    source
        .lines()
        .find_map(|l| l.strip_prefix(prefix.as_str()))
        .unwrap_or_else(|| panic!("no {key} line: {source}"))
        .trim()
}

#[test]
fn text_to_cad_runs_as_a_third_backend_with_its_own_cad() {
    let root = fixture("t2c");
    let tools = Tools::new("t2c");
    let prompt = root.with_extension("prompt.txt");
    let mut env = tools.env();
    env.push(("FAKE_AGENT_PROMPT_OUT", prompt.to_str().unwrap().into()));
    let out = bench_with(&root, &["--suite", "tasks", "--backends", THREE], &env);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        last_line(&out),
        "tasks cadai 1/1, build123d 1/1, text-to-cad 1/1"
    );

    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    let rows = rows.as_array().unwrap();
    let backends: Vec<&str> = rows
        .iter()
        .map(|r| r["backend"].as_str().unwrap())
        .collect();
    assert_eq!(backends, ["cadai", "build123d", "text-to-cad"]);
    // Each session sees only its own `cad`: cadai's, none, text-to-cad's. The program beside
    // the foreign `cad` in the inherited PATH stays reachable.
    let cads = [
        tools.path("cadai/cad"),
        String::new(),
        tools.path("t2c/bin/cad"),
    ];
    for (row, cad) in rows.iter().zip(&cads) {
        assert_eq!(row["task"], "cube");
        for flag in ["valid", "volume", "bbox", "face_types"] {
            assert_eq!(row[flag], true, "{flag}: {row}");
        }
        assert!(row["error"].is_null(), "{row}");
        let source = row["source"].as_str().unwrap();
        assert_eq!(source_line(source, "cad"), cad, "{}", row["backend"]);
        assert_eq!(source_line(source, "tool"), "yes", "{}", row["backend"]);
        // Isolation: only the prompt is in the job dir.
        assert!(source.contains("prompt.md"), "{source}");
        assert!(!source.contains("reference.json"), "{source}");
    }
    // text-to-cad: the source is the model script (not the STEP), the row records the pinned
    // install, and the session runs without telemetry and self-update.
    let t2c = &rows[2];
    let source = t2c["source"].as_str().unwrap();
    assert!(source.contains("from cad import model"), "{source}");
    assert!(!source.contains("ISO-10303-21"), "{source}");
    assert_eq!(t2c["backend_version"], "cad 9.9.9, plugin abc123");
    assert_eq!(
        source_line(source, "env"),
        "DO_NOT_TRACK=1 CAD_TELEMETRY=0 CAD_UPDATE_CHECK=0"
    );
    for row in &rows[..2] {
        assert!(row.get("backend_version").is_none(), "{row}");
    }
    // The last session (text-to-cad) is asked for the script and its STEP export.
    let text = fs::read_to_string(&prompt).unwrap();
    assert!(
        text.contains("model.py") && text.contains("model.step"),
        "{text}"
    );
    assert!(text.contains("Read prompt.md"), "{text}");

    // One trace per session; the advantage report leaves text-to-cad out without an error.
    let trace = read(root.join(format!("bench/results/trace-{DATE}.json")));
    let traced: Vec<&str> = trace["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["backend"].as_str().unwrap())
        .collect();
    assert_eq!(traced, ["cadai", "build123d", "text-to-cad"]);
    let advantage = read(root.join("bench/results/advantage.json"));
    assert_eq!(advantage["skipped"], json!([]));
    assert_eq!(advantage["units"].as_array().unwrap().len(), 1);
    let _ = fs::remove_file(prompt);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn default_backends_isolate_cad_too() {
    // Without --backends: cadai and build123d. build123d sees no `cad`, cadai only its own.
    let root = fixture("t2c-default");
    let tools = Tools::new("t2c-default");
    let out = bench_with(&root, &["--suite", "tasks"], &tools.env());
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "tasks cadai 1/1, build123d 1/1");
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    let rows = rows.as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (row, cad) in rows.iter().zip([tools.path("cadai/cad"), String::new()]) {
        let source = row["source"].as_str().unwrap();
        assert_eq!(source_line(source, "cad"), cad, "{}", row["backend"]);
        assert_eq!(source_line(source, "tool"), "yes", "{}", row["backend"]);
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn text_to_cad_without_a_step_export_is_an_error() {
    let root = fixture("t2c-nostep");
    let tools = Tools::new("t2c-nostep");
    let mut env = tools.env();
    env.push(("FAKE_AGENT_NO_STEP", "1".into()));
    let out = bench_with(&root, &["--suite", "tasks", "--backends", THREE], &env);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        last_line(&out),
        "tasks cadai 1/1, build123d 1/1, text-to-cad 0/1"
    );
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    let t2c = &rows[2];
    assert_eq!(t2c["valid"], false, "{t2c}");
    assert!(
        t2c["error"]
            .as_str()
            .unwrap()
            .contains("agent wrote no model.step"),
        "{t2c}"
    );
    // The script stays as the source.
    assert!(
        t2c["source"]
            .as_str()
            .unwrap()
            .contains("from cad import model"),
        "{t2c}"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn text_to_cad_parts_are_scripts_and_step_exports() {
    let root = parts_fixture("t2c-parts", 10);
    let tools = Tools::new("t2c-parts");
    let prompt = root.with_extension("prompt.txt");
    let mut env = tools.env();
    env.push(("FAKE_AGENT_PROMPT_OUT", prompt.to_str().unwrap().into()));
    let out = bench_with(&root, &["--suite", "tasks", "--backends", THREE], &env);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        last_line(&out),
        "tasks cadai 1/1, build123d 1/1, text-to-cad 1/1"
    );
    let text = fs::read_to_string(&prompt).unwrap();
    for file in ["a.py", "b.py", "a.step", "b.step"] {
        assert!(text.contains(file), "{file}: {text}");
    }
    let rows = read(root.join(format!("bench/results/{DATE}.json")));
    let source = rows[2]["source"].as_str().unwrap();
    assert!(
        source.contains("# a.py\n") && source.contains("# b.py\n"),
        "{source}"
    );
    let _ = fs::remove_file(prompt);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn backends_list_is_checked() {
    let root = fixture("t2c-usage");
    let tools = Tools::new("t2c-usage");
    let head = git(&root, &["rev-parse", "HEAD"]);
    for (args, needle) in [
        (
            vec!["--suite", "tasks", "--backends", "cadai,freecad"],
            "freecad",
        ),
        (
            vec!["--suite", "tasks", "--backends", "cadai,cadai"],
            "twice",
        ),
        (
            vec!["--suite", "tasks", "--backends", "build123d,text-to-cad"],
            "cadai",
        ),
        (vec!["--suite", "tasks", "--backends", ""], "--backends"),
        (vec!["--suite", "tasks", "--backends"], "--backends"),
        // One unit with three backends takes three sessions.
        (
            vec!["--suite", "tasks", "--backends", THREE, "--limit", "2"],
            "--limit",
        ),
    ] {
        let out = bench_with(&root, &args, &tools.env());
        assert!(!out.status.success(), "{args:?}: {out:?}");
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(err.contains(needle), "{args:?}: {err}");
        assert_eq!(git(&root, &["rev-parse", "HEAD"]), head, "{args:?}");
    }
    // --limit 3 runs the one unit with all three backends.
    let out = bench_with(
        &root,
        &["--suite", "tasks", "--backends", THREE, "--limit", "3"],
        &tools.env(),
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        last_line(&out),
        "tasks cadai 1/1, build123d 1/1, text-to-cad 1/1"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_install_runs_only_after_the_backends_are_checked() {
    // T160 review: the text-to-cad install (network, ~690 MB) must not run for a run that
    // fails its argument checks. BENCH_T2C_INSTALL replaces the installer with a recorder.
    let root = fixture("t2c-install");
    let tools = Tools::new("t2c-install");
    let log = tools.dir.join("install.log");
    let installer = tools.dir.join("install.sh");
    fs::write(
        &installer,
        format!("#!/bin/sh\necho \"$1\" >>{}\n", log.display()),
    )
    .unwrap();
    Command::new("chmod")
        .args(["+x", installer.to_str().unwrap()])
        .status()
        .unwrap();
    let mut env = tools.env();
    env.push(("BENCH_T2C_INSTALL", installer.to_str().unwrap().into()));
    for args in [
        vec!["--suite", "tasks", "--backends", "cadai,cadai,text-to-cad"],
        vec!["--suite", "all", "--backends", "cadai,text-to-cad,freecad"],
    ] {
        let out = bench_with(&root, &args, &env);
        assert!(!out.status.success(), "{args:?}: {out:?}");
        assert!(!log.exists(), "{args:?}: the installer ran");
    }
    let out = bench_with(&root, &["--suite", "tasks", "--backends", THREE], &env);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(fs::read_to_string(&log).unwrap().trim(), tools.path("t2c"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn modelmania_with_text_to_cad_skips_a_date_that_ran() {
    // T164: a ModelMania run with text-to-cad on a published date is skipped, as with the
    // default backends; the published file stays as it was.
    let root = fixture("t2c-skip");
    let tools = Tools::new("t2c-skip");
    let out = bench_with(&root, &["--suite", "modelmania"], &tools.env());
    assert!(out.status.success(), "{out:?}");
    let path = root.join(format!("bench/results/modelmania-{DATE}.json"));
    let before = fs::read(&path).unwrap();
    let head = git(&root, &["rev-parse", "HEAD"]);
    let out = bench_with(
        &root,
        &["--suite", "modelmania", "--backends", THREE],
        &tools.env(),
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(git(&root, &["rev-parse", "HEAD"]), head);
    fs::remove_dir_all(root).unwrap();
}

/// T164: the three sides of a ModelMania publication.
const SIDES: [&str; 3] = ["cadai", "build123d", "text-to-cad"];

#[test]
fn modelmania_runs_text_to_cad_as_a_third_side() {
    // Fixture year 2099: density 1e-3 g/mm³; the fake agent's Phase 1 cube is 1000 mm³ = 1 g,
    // its Phase 2 block 10 × 10 × 20 = 2000 mm³ = 2 g (the official answers).
    let root = fixture("t2c-mania");
    let tools = Tools::new("t2c-mania");
    let prompt = root.with_extension("prompt.txt");
    let mut env = tools.env();
    env.push(("FAKE_AGENT_PROMPT_OUT", prompt.to_str().unwrap().into()));
    let out = bench_with(&root, &["--suite", "modelmania", "--backends", THREE], &env);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "modelmania phase1 1/1, phase2 1/1");

    let mania = read(root.join(format!("bench/results/modelmania-{DATE}.json")));
    let mut keys: Vec<&str> = mania
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, ["build123d", "cadai", "text-to-cad"]);
    let cads = [
        tools.path("cadai/cad"),
        String::new(),
        tools.path("t2c/bin/cad"),
    ];
    for (backend, cad) in SIDES.iter().zip(&cads) {
        let side = &mania[*backend];
        assert_eq!(
            side["summary"], "phase1 1/1, phase2 1/1",
            "{backend}: {side}"
        );
        let year = &side["years"]["2099"];
        assert_eq!(year["passed"], json!([true, true]), "{backend}: {year}");
        assert_eq!(year["tier"], json!(["official", "official"]), "{backend}");
        let report = &year["report"];
        assert!(report["error"].is_null(), "{backend}: {report}");
        assert_eq!(report["tokens"], 120, "{backend}");
        assert_eq!(report["tool_calls"], 2, "{backend}");
        for (phase, mass) in [("phase1", 1.0), ("phase2", 2.0)] {
            assert_eq!(report[phase]["valid"], true, "{backend} {phase}");
            let measured = report[phase]["mass_g"].as_f64().unwrap();
            assert!(
                (measured - mass).abs() < 1e-9,
                "{backend} {phase}: {measured}"
            );
            let source = report[phase]["source"].as_str().unwrap();
            assert_eq!(source_line(source, "cad"), cad, "{backend} {phase}");
            assert!(source.contains("task.md"), "{backend}: {source}");
            assert!(!source.contains("manifest.json"), "{backend}: {source}");
        }
    }
    // Same shape on every side: the text-to-cad report has the keys of the build123d report,
    // plus the pin.
    let keys_of = |backend: &str| -> Vec<String> {
        let mut k: Vec<String> = mania[backend]["years"]["2099"]["report"]
            .as_object()
            .unwrap()
            .keys()
            .filter(|k| *k != "backend_version")
            .cloned()
            .collect();
        k.sort();
        k
    };
    assert_eq!(keys_of("text-to-cad"), keys_of("build123d"));
    let t2c = &mania["text-to-cad"]["years"]["2099"]["report"];
    assert_eq!(t2c["backend_version"], "cad 9.9.9, plugin abc123");
    for backend in ["cadai", "build123d"] {
        let report = &mania[backend]["years"]["2099"]["report"];
        assert!(
            report.get("backend_version").is_none(),
            "{backend}: {report}"
        );
    }
    // The source is the model script, not its STEP export.
    for phase in ["phase1", "phase2"] {
        let source = t2c[phase]["source"].as_str().unwrap();
        assert!(source.contains("from cad import model"), "{source}");
        assert!(!source.contains("ISO-10303-21"), "{source}");
    }
    // The last session (text-to-cad) is asked for both scripts and their STEP exports.
    let text = fs::read_to_string(&prompt).unwrap();
    for file in ["phase1.py", "phase1.step", "phase2.py", "phase2.step"] {
        assert!(text.contains(file), "{file}: {text}");
    }
    assert!(text.contains("bench/modelmania/"), "{text}");

    // One trace per session; the advantage report pairs cadai with text-to-cad on 2099.
    let trace = read(root.join(format!("bench/results/trace-{DATE}.json")));
    let traced: Vec<(&str, &str)> = trace["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["unit"].as_str().unwrap(), s["backend"].as_str().unwrap()))
        .collect();
    assert_eq!(
        traced,
        [
            ("2099", "cadai"),
            ("2099", "build123d"),
            ("2099", "text-to-cad")
        ]
    );
    let advantage = read(root.join("bench/results/advantage.json"));
    assert_eq!(advantage["skipped"], json!([]));
    let other = &advantage["others"]["text-to-cad"];
    assert_eq!(other["skipped"], json!([]), "{other}");
    let units: Vec<&str> = other["units"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["unit"].as_str().unwrap())
        .collect();
    assert_eq!(units, ["2099 phase1", "2099 phase2"]);
    let _ = fs::remove_file(prompt);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn all_suites_run_with_three_backends() {
    let root = fixture("t2c-all");
    let tools = Tools::new("t2c-all");
    let out = bench_with(
        &root,
        &["--suite", "all", "--backends", THREE],
        &tools.env(),
    );
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        last_line(&out),
        "tasks cadai 1/1, build123d 1/1, text-to-cad 1/1; modelmania phase1 1/1, phase2 1/1"
    );
    let mania = read(root.join(format!("bench/results/modelmania-{DATE}.json")));
    for backend in SIDES {
        assert_eq!(
            mania[backend]["years"]["2099"]["passed"],
            json!([true, true]),
            "{backend}"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn modelmania_limit_takes_one_year_with_three_backends() {
    // One year with three backends takes three sessions: --limit 2 is too small, 3 runs it.
    let root = fixture("t2c-mania-limit");
    let tools = Tools::new("t2c-mania-limit");
    let args = |limit: &'static str| {
        [
            "--suite",
            "modelmania",
            "--backends",
            THREE,
            "--limit",
            limit,
        ]
    };
    let out = bench_with(&root, &args("2"), &tools.env());
    assert!(!out.status.success(), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("--limit"),
        "{out:?}"
    );
    let out = bench_with(&root, &args("3"), &tools.env());
    assert!(out.status.success(), "{out:?}");
    assert_eq!(last_line(&out), "modelmania phase1 1/1, phase2 1/1");
    let mania = read(root.join(format!("bench/results/modelmania-{DATE}.json")));
    assert_eq!(mania["text-to-cad"]["summary"], "phase1 1/1, phase2 1/1");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn modelmania_text_to_cad_without_a_step_export_fails_the_phase() {
    let root = fixture("t2c-mania-nostep");
    let tools = Tools::new("t2c-mania-nostep");
    let mut env = tools.env();
    env.push(("FAKE_AGENT_NO_STEP", "1".into()));
    let out = bench_with(&root, &["--suite", "modelmania", "--backends", THREE], &env);
    assert!(out.status.success(), "{out:?}");
    let mania = read(root.join(format!("bench/results/modelmania-{DATE}.json")));
    let year = &mania["text-to-cad"]["years"]["2099"];
    assert_eq!(year["passed"], json!([false, false]), "{year}");
    let report = &year["report"];
    let error = report["error"].as_str().unwrap();
    for file in ["phase1.step", "phase2.step"] {
        assert!(error.contains(&format!("agent wrote no {file}")), "{error}");
    }
    for phase in ["phase1", "phase2"] {
        assert_eq!(report[phase]["valid"], false, "{report}");
        // The script stays as the source.
        let source = report[phase]["source"].as_str().unwrap();
        assert!(source.contains("from cad import model"), "{source}");
    }
    // The other sides are unaffected (FAKE_AGENT_NO_STEP touches only text-to-cad).
    for backend in ["cadai", "build123d"] {
        assert_eq!(
            mania[backend]["years"]["2099"]["passed"],
            json!([true, true])
        );
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn modelmania_text_to_cad_without_its_pin_is_an_error() {
    // The pin comes from the install's `version` file; without it the report says so.
    let root = fixture("t2c-mania-nopin");
    let tools = Tools::new("t2c-mania-nopin");
    fs::remove_file(tools.dir.join("t2c/version")).unwrap();
    let out = bench_with(
        &root,
        &["--suite", "modelmania", "--backends", THREE],
        &tools.env(),
    );
    assert!(out.status.success(), "{out:?}");
    let mania = read(root.join(format!("bench/results/modelmania-{DATE}.json")));
    let report = &mania["text-to-cad"]["years"]["2099"]["report"];
    assert!(report["backend_version"].is_null(), "{report}");
    let error = report["error"].as_str().unwrap();
    assert!(error.contains("bench-text-to-cad.sh"), "{error}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_installer_keeps_a_foreign_dir() {
    // T160 review: a home that exists, holds files and has no install of this script is not
    // deleted. No network: the script stops before it installs anything.
    let tools = Tools::new("t2c-foreign");
    let home = tools.dir.join("foreign");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join("keep.txt"), "mine\n").unwrap();
    let out = Command::new("../scripts/bench-text-to-cad.sh")
        .arg(&home)
        .output()
        .unwrap();
    assert!(!out.status.success(), "{out:?}");
    assert!(home.join("keep.txt").exists());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(home.to_str().unwrap()),
        "{out:?}"
    );
}
