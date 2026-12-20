//! T165: the advantage report compares cadai with every other backend in the results.
//! Expected values are sums and ratios of the fixture numbers below, computed by hand.

use std::fs;
use std::path::PathBuf;

use cad_evals::advantage::{readme_block, report};
use serde_json::{json, Value};

const T2C: &str = "text-to-cad";

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "cadai-advantage-backends-{name}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// usage = [input, output, tool calls, wall ms]; one turn.
fn task(name: &str, backend: &str, pass: bool, usage: [u64; 4]) -> Value {
    let [input, output, tools, wall] = usage;
    json!({
        "task": name, "backend": backend,
        "valid": true, "volume": pass, "bbox": true, "face_types": true,
        "input_tokens": input, "output_tokens": output, "turns": 1, "tool_calls": tools,
        "wall_ms": wall, "source": "", "error": null,
    })
}

/// usage = [input, output, tool calls, wall ms]; one turn, phase 1 official.
fn year(pass: bool, usage: [u64; 4]) -> Value {
    let [input, output, tools, wall] = usage;
    json!({
        "passed": [pass, null], "tier": ["official", null], "wall_ms": wall,
        "report": {"tokens": input + output, "input_tokens": input, "output_tokens": output,
                   "turns": 1, "tool_calls": tools, "error": null, "phase1": null, "phase2": null},
    })
}

/// Run 2026-03-01:
/// - tasks: cube on all three backends; slot on cadai and build123d only (skipped for the
///   text-to-cad pair only).
/// - ModelMania: 2001 on all three; 2002 on build123d and text-to-cad only (no cadai: skipped
///   in both pairs).
///
/// With `t2c = false` the text-to-cad rows and years are left out.
fn fixture(name: &str, t2c: bool) -> PathBuf {
    let dir = dir(name);
    let mut rows = vec![
        task("cube", "cadai", true, [100, 10, 4, 1000]),
        task("cube", "build123d", true, [200, 20, 8, 2000]),
        task("slot", "cadai", true, [100, 10, 2, 1000]),
        task("slot", "build123d", false, [100, 10, 2, 1000]),
    ];
    let mut mania = json!({
        "cadai": {"summary": "", "years": {"2001": year(true, [900, 100, 4, 10000])}},
        "build123d": {"summary": "", "years": {
            "2001": year(true, [600, 100, 5, 8000]),
            "2002": year(true, [1, 1, 1, 1]),
        }},
    });
    if t2c {
        rows.insert(2, task("cube", T2C, false, [400, 40, 16, 4000]));
        mania[T2C] = json!({"summary": "", "years": {
            "2001": year(false, [1800, 200, 8, 20000]),
            "2002": year(true, [1, 1, 1, 1]),
        }});
    }
    fs::write(dir.join("2026-03-01.json"), json!(rows).to_string()).unwrap();
    fs::write(dir.join("modelmania-2026-03-01.json"), mania.to_string()).unwrap();
    dir
}

/// costs = [input, output, tokens, turns, tool calls, wall]
fn side(passed: u64, scored: u64, costs: [u64; 6]) -> Value {
    let [input, output, tokens, turns, tools, wall] = costs;
    json!({
        "passed": passed, "scored": scored,
        "input_tokens": input, "output_tokens": output, "tokens": tokens,
        "turns": turns, "tool_calls": tools, "wall_ms": wall,
    })
}

/// A text-to-cad pair entry. Success ratio: text-to-cad passes nothing here, so cadai's rate
/// over 0 is undefined (null), as for build123d.
fn entry(pairs: u64, cadai: Value, t2c: Value, ratios: [f64; 6]) -> Value {
    let [input, output, tokens, turns, tools, wall] = ratios;
    json!({
        "pairs": pairs, "cadai": cadai, T2C: t2c,
        "ratio": {"success": null, "input_tokens": input, "output_tokens": output,
                  "tokens": tokens, "turns": turns, "tool_calls": tools, "wall_ms": wall},
    })
}

/// cube: cadai 100/10/110 tokens, 1 turn, 4 tools, 1000 ms, passed; text-to-cad 400/40/440,
/// 1 turn, 16 tools, 4000 ms, failed.
fn cube() -> Value {
    entry(
        1,
        side(1, 1, [100, 10, 110, 1, 4, 1000]),
        side(0, 1, [400, 40, 440, 1, 16, 4000]),
        [0.25, 0.25, 0.25, 1.0, 0.25, 0.25],
    )
}

/// 2001: cadai 900/100/1000, 1 turn, 4 tools, 10000 ms, passed; text-to-cad 1800/200/2000,
/// 1 turn, 8 tools, 20000 ms, failed.
fn y2001() -> Value {
    entry(
        1,
        side(1, 1, [900, 100, 1000, 1, 4, 10000]),
        side(0, 1, [1800, 200, 2000, 1, 8, 20000]),
        [0.5, 0.5, 0.5, 1.0, 0.5, 0.5],
    )
}

fn with_key(key: &str, value: &str, entry: Value) -> Value {
    let mut out = json!({ key: value });
    out.as_object_mut()
        .unwrap()
        .extend(entry.as_object().unwrap().clone());
    out
}

#[test]
fn text_to_cad_pair_values() {
    let dir = fixture("values", true);
    let (json, _) = report(&dir).unwrap();
    let t2c = &json["others"][T2C];
    assert_eq!(
        t2c["skipped"],
        json!([
            {"run": "2026-03-01", "suite": "tasks", "unit": "slot", "missing": T2C},
            {"run": "2026-03-01", "suite": "modelmania", "unit": "2002", "missing": "cadai"},
        ]),
        "{t2c}"
    );
    let unit = |suite: &str, name: &str, tier: Option<&str>, entry: Value| {
        let mut unit = json!({"suite": suite, "unit": name, "tier": tier});
        unit.as_object_mut()
            .unwrap()
            .extend(entry.as_object().unwrap().clone());
        unit
    };
    assert_eq!(
        t2c["units"],
        json!([
            unit("modelmania", "2001 phase1", Some("official"), y2001()),
            unit("tasks", "cube", None, cube()),
        ]),
        "{t2c}"
    );
    // all = cube + 2001: input 1000/2200, output 110/240, tokens 1110/2440, turns 2/2,
    // tools 8/24, wall 11000/24000.
    let all = entry(
        2,
        side(2, 2, [1000, 110, 1110, 2, 8, 11000]),
        side(0, 2, [2200, 240, 2440, 2, 24, 24000]),
        [
            1000.0 / 2200.0,
            110.0 / 240.0,
            1110.0 / 2440.0,
            1.0,
            8.0 / 24.0,
            11000.0 / 24000.0,
        ],
    );
    assert_eq!(
        t2c["groups"],
        json!([
            with_key("group", "tasks", cube()),
            with_key("group", "modelmania", y2001()),
            with_key("group", "modelmania official", y2001()),
            with_key("group", "all", all),
        ]),
        "{t2c}"
    );
    let others: Vec<&String> = json["others"].as_object().unwrap().keys().collect();
    assert_eq!(others, [T2C], "only text-to-cad is another backend");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn build123d_numbers_do_not_change() {
    let with = fixture("same-with", true);
    let without = fixture("same-without", false);
    let (json_with, md_with) = report(&with).unwrap();
    let (json_without, md_without) = report(&without).unwrap();
    for key in ["runs", "skipped", "units", "groups"] {
        assert_eq!(json_with[key], json_without[key], "{key}");
    }
    assert_eq!(json_without["others"], json!({}));
    // A value by hand: tasks = cube + slot, cadai 2/2, build123d 1/2, input 200/300.
    let tasks = &json_with["groups"][0];
    assert_eq!(tasks["group"], "tasks");
    assert_eq!(tasks["pairs"], 2);
    assert_eq!(tasks["build123d"]["passed"], 1);
    assert_eq!(tasks["ratio"]["input_tokens"], 200.0 / 300.0);
    // The build123d sections come first and stay as they were.
    assert!(
        md_with.starts_with(&md_without),
        "with:\n{md_with}\nwithout:\n{md_without}"
    );
    fs::remove_dir_all(with).unwrap();
    fs::remove_dir_all(without).unwrap();
}

#[test]
fn markdown_has_a_text_to_cad_section() {
    let dir = fixture("markdown", true);
    let (_, md) = report(&dir).unwrap();
    let at = md
        .find("cadai vs text-to-cad")
        .unwrap_or_else(|| panic!("no text-to-cad section:\n{md}"));
    let section = &md[at..];
    for text in [
        "success text-to-cad",
        // tasks totals: 1 pair, 1/1 vs 0/1, success –, input/output/tokens 0.25, turns 1.00,
        // tool calls 0.25, wall 0.25.
        "| tasks | 1 | 1/1 | 0/1 | – | 0.25 | 0.25 | 0.25 | 1.00 | 0.25 | 0.25 |",
        "| tasks cube |",
        "| modelmania 2001 phase1 | official |",
        "- 2026-03-01 tasks slot: no text-to-cad session",
        "- 2026-03-01 modelmania 2002: no cadai session",
    ] {
        assert!(section.contains(text), "{text} missing:\n{section}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn readme_block_has_one_line_per_other_backend() {
    let with = fixture("readme-with", true);
    let without = fixture("readme-without", false);
    let block_with = readme_block(&report(&with).unwrap().0);
    let block_without = readme_block(&report(&without).unwrap().0);
    // all: cadai 2/2, text-to-cad 0/2; input 1000/2200 = 0.45, output 110/240 = 0.46,
    // tool calls 8/24 = 0.33, wall 11000/24000 = 0.46.
    let line = "- text-to-cad: cadai 2/2, text-to-cad 0/2 over 2 pairs; \
                cadai / text-to-cad ratios: input tokens 0.45, output tokens 0.46, \
                tool calls 0.33, wall time 0.46.";
    let lines: Vec<&str> = block_with.lines().collect();
    assert_eq!(
        lines.iter().filter(|l| **l == line).count(),
        1,
        "no line `{line}` in\n{block_with}"
    );
    let rest: Vec<&str> = lines.into_iter().filter(|l| *l != line).collect();
    assert_eq!(rest, block_without.lines().collect::<Vec<_>>());
    assert!(!block_without.contains(T2C), "{block_without}");
    fs::remove_dir_all(with).unwrap();
    fs::remove_dir_all(without).unwrap();
}

#[test]
fn a_row_without_a_backend_names_the_row() {
    let dir = dir("no-backend");
    fs::write(
        dir.join("2026-03-01.json"),
        json!([task("cube", "cadai", true, [1, 1, 1, 1]), {"task": "cube"}]).to_string(),
    )
    .unwrap();
    let error = report(&dir).unwrap_err();
    assert!(
        // Any backend name is valid now, so the error asks for a name, not for cadai or
        // build123d.
        error.contains("2026-03-01.json")
            && error.contains("row 1")
            && error.contains("expected a backend name"),
        "{error}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_mania_backend_without_years_names_the_backend() {
    let dir = dir("no-years");
    fs::write(
        dir.join("modelmania-2026-03-01.json"),
        json!({
            "cadai": {"summary": "", "years": {"2001": year(true, [1, 1, 1, 1])}},
            T2C: {"summary": ""},
        })
        .to_string(),
    )
    .unwrap();
    let error = report(&dir).unwrap_err();
    assert!(error.contains("text-to-cad.years"), "{error}");
    fs::remove_dir_all(dir).unwrap();
}
