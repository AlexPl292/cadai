//! T150: the README benchmark block is generated from `bench/results/advantage.json`.
//!
//! Provenance: the fixture sums and ratios below are computed by hand from the fixture rows
//! (comments next to each row of the expected block). The repo check compares the README with
//! the generator output for the committed report; no expected value comes from a cadai model.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use cad_evals::advantage::{
    check_readme, readme_block, report, splice_readme, README_BEGIN, README_END,
};
use serde_json::{json, Value};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadai-readme-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// usage = [input, output, tool calls, wall ms]
fn task(name: &str, backend: &str, pass: bool, usage: [u64; 4]) -> Value {
    let [input, output, tools, wall] = usage;
    json!({
        "task": name, "backend": backend,
        "valid": true, "volume": pass, "bbox": true, "face_types": true,
        "input_tokens": input, "output_tokens": output, "turns": 1, "tool_calls": tools,
        "wall_ms": wall, "source": "", "error": null,
    })
}

/// usage = [input, output, tool calls, wall ms]
fn year(usage: [u64; 4]) -> Value {
    let [input, output, tools, wall] = usage;
    json!({
        "passed": [true, null], "tier": ["official", null], "wall_ms": wall,
        "report": {"tokens": input + output, "input_tokens": input, "output_tokens": output,
                   "turns": 1, "tool_calls": tools, "error": null, "phase1": null, "phase2": null},
    })
}

/// Runs 2026-02-01 (tasks cube, slot) and 2026-02-03-1200 (ModelMania 2001).
fn fixture(name: &str) -> PathBuf {
    let dir = dir(name);
    let write = |file: &str, value: Value| fs::write(dir.join(file), value.to_string()).unwrap();
    write(
        "2026-02-01.json",
        json!([
            task("cube", "cadai", true, [300, 30, 4, 2000]),
            task("cube", "build123d", true, [200, 20, 8, 4000]),
            task("slot", "cadai", false, [100, 10, 2, 1000]),
            task("slot", "build123d", true, [200, 30, 2, 1000]),
        ]),
    );
    write(
        "modelmania-2026-02-03-1200.json",
        json!({
            "cadai": {"summary": "", "years": {"2001": year([900, 100, 4, 10000])}},
            "build123d": {"summary": "", "years": {"2001": year([600, 100, 5, 8000])}},
        }),
    );
    dir
}

/// The block for `fixture`, by hand.
fn fixture_block() -> String {
    [
        README_BEGIN,
        "",
        "Paired runs from 2026-02-01 to 2026-02-03 ([advantage.md](bench/results/advantage.md)). \
         Ratios are cadai / build123d; below 1 favours cadai.",
        "",
        "| suite | pairs | cadai | build123d | input tokens | output tokens | tool calls | wall time |",
        "|---|---|---|---|---|---|---|---|",
        // input 400/400, output 40/50, tools 6/10, wall 3000/5000
        "| tasks | 2 | 1/2 | 2/2 | 1.00 | 0.80 | 0.60 | 0.60 |",
        // input 900/600, output 100/100, tools 4/5, wall 10000/8000
        "| ModelMania | 1 | 1/1 | 1/1 | 1.50 | 1.00 | 0.80 | 1.25 |",
        // input 1300/1000, output 140/150, tools 10/15, wall 13000/13000
        "| all | 3 | 2/3 | 3/3 | 1.30 | 0.93 | 0.67 | 1.00 |",
        "",
        "- Success: **build123d solves more**, cadai 2/3, build123d 3/3.",
        "- Input tokens: cadai uses 1.30 times the input tokens of build123d over 3 pairs.",
        "",
        README_END,
        "",
    ]
    .join("\n")
}

#[test]
fn fixture_run_gives_the_known_block() {
    let dir = fixture("known");
    let (json, _) = report(&dir).unwrap();
    assert_eq!(readme_block(&json), fixture_block());
    fs::remove_dir_all(dir).unwrap();
}

/// A hand-made report with only the `all` group.
fn all_only(runs: &[&str], passed: [u64; 4], input: Option<f64>) -> Value {
    let [pc, sc, pb, sb] = passed;
    json!({
        "runs": runs,
        "skipped": [],
        "units": [],
        "groups": [{
            "group": "all", "pairs": 4,
            "cadai": {"passed": pc, "scored": sc},
            "build123d": {"passed": pb, "scored": sb},
            "ratio": {"success": null, "input_tokens": input, "output_tokens": null,
                      "tokens": null, "turns": null, "tool_calls": null, "wall_ms": null},
        }],
    })
}

#[test]
fn verdict_follows_the_success_counts() {
    let cases = [
        (
            [5, 6, 5, 6],
            "- Success: **no measured win yet**, 5/6 for each backend.",
        ),
        (
            [2, 4, 1, 2],
            "- Success: **no measured win yet**, cadai 2/4, build123d 1/2.",
        ),
        (
            [6, 6, 5, 6],
            "- Success: **cadai solves more**, cadai 6/6, build123d 5/6.",
        ),
        (
            [4, 6, 5, 6],
            "- Success: **build123d solves more**, cadai 4/6, build123d 5/6.",
        ),
    ];
    for (passed, line) in cases {
        let block = readme_block(&all_only(&["2026-02-01"], passed, Some(0.5)));
        assert!(
            block.lines().any(|l| l == line),
            "{passed:?}: no line `{line}` in\n{block}"
        );
    }
}

#[test]
fn one_run_and_missing_ratios() {
    let block = readme_block(&all_only(&["2026-02-01-0900"], [1, 1, 1, 1], None));
    assert!(
        block.contains("Paired runs on 2026-02-01 ([advantage.md]"),
        "{block}"
    );
    assert!(
        block
            .lines()
            .any(|l| l == "| all | 4 | 1/1 | 1/1 | – | – | – | – |"),
        "{block}"
    );
    assert!(!block.contains("Input tokens"), "{block}");
    assert!(!block.contains("| tasks |"), "{block}");
    assert!(!block.contains("| ModelMania |"), "{block}");
}

#[test]
fn splice_replaces_only_the_block() {
    let old = format!("# t\n\nintro 1.5\n{README_BEGIN}\nold 2.5\n{README_END}\noutro 3.5\n");
    let new = format!("{README_BEGIN}\nnew\n{README_END}\n");
    assert_eq!(
        splice_readme(&old, &new).unwrap(),
        format!("# t\n\nintro 1.5\n{README_BEGIN}\nnew\n{README_END}\noutro 3.5\n")
    );
}

#[test]
fn splice_needs_one_pair_of_markers() {
    let block = format!("{README_BEGIN}\nnew\n{README_END}\n");
    let bad = [
        "# t\nno block\n".to_string(),
        format!("# t\n{README_BEGIN}\nno end\n"),
        format!("# t\n{README_END}\n{README_BEGIN}\n"),
        format!("{README_BEGIN}\na\n{README_END}\n{README_BEGIN}\nb\n{README_END}\n"),
    ];
    for readme in bad {
        let err = splice_readme(&readme, &block).expect_err(&readme);
        assert!(
            err.contains("<!-- bench:begin") && err.contains(README_END),
            "the error names both markers: {err}"
        );
    }
}

#[test]
fn check_rejects_swapped_ratios() {
    let dir = fixture("swap");
    let (json, _) = report(&dir).unwrap();
    let good = format!("# t\n\n{}\nend\n", fixture_block());
    check_readme(&good, &json).unwrap();
    // The input-token ratios of the tasks row (1.00) and the ModelMania row (1.50) swapped:
    // every number still appears in the report, but not in its own row.
    let swapped = good
        .replace(
            "| tasks | 2 | 1/2 | 2/2 | 1.00 |",
            "| tasks | 2 | 1/2 | 2/2 | 1.50 |",
        )
        .replace(
            "| ModelMania | 1 | 1/1 | 1/1 | 1.50 |",
            "| ModelMania | 1 | 1/1 | 1/1 | 1.00 |",
        );
    assert_ne!(swapped, good);
    let err = check_readme(&swapped, &json).expect_err("swapped ratios pass");
    assert!(err.contains("| tasks | 2 | 1/2 | 2/2 | 1.50 |"), "{err}");
    assert!(
        err.contains("--readme README.md"),
        "the error says how to regenerate: {err}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn repo_readme_block_matches_the_committed_report() {
    let report: Value = serde_json::from_slice(
        &fs::read(root().join("bench/results/advantage.json")).expect("advantage.json"),
    )
    .unwrap();
    let readme = fs::read_to_string(root().join("README.md")).expect("README.md");
    if let Err(e) = check_readme(&readme, &report) {
        panic!("{e}");
    }
}

#[test]
fn bin_rewrites_the_readme_block() {
    let dir = fixture("bin");
    let readme = dir.join("README.md");
    fs::write(
        &readme,
        format!("# t\n\n{README_BEGIN}\nold\n{README_END}\n\ntail\n"),
    )
    .unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_advantage"))
        .arg(&dir)
        .arg("--readme")
        .arg(&readme)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        fs::read_to_string(&readme).unwrap(),
        format!("# t\n\n{}\ntail\n", fixture_block())
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bin_reports_bad_arguments_and_missing_markers() {
    let dir = fixture("binbad");
    let out = Command::new(env!("CARGO_BIN_EXE_advantage"))
        .arg(&dir)
        .arg("--bogus")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("--readme"),
        "{out:?}"
    );

    let readme = dir.join("README.md");
    fs::write(&readme, "# t\nno block\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_advantage"))
        .arg(&dir)
        .arg("--readme")
        .arg(&readme)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("bench:begin"),
        "{out:?}"
    );
    assert_eq!(fs::read_to_string(&readme).unwrap(), "# t\nno block\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn check_names_a_missing_final_newline() {
    // T150 review: a block whose end marker is the last line without a newline gave an error
    // with an empty diff.
    let dir = fixture("eof");
    let (json, _) = report(&dir).unwrap();
    let readme = format!("# t\n\n{}", fixture_block().trim_end_matches('\n'));
    let err = check_readme(&readme, &json).expect_err("a block without its final newline");
    assert!(err.contains("newline"), "the error names the cause: {err}");
    fs::remove_dir_all(dir).unwrap();
}
