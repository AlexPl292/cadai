//! T130: the paired cadai vs build123d report over published bench results.
//! Expected values are sums and ratios of the fixture numbers below, computed by hand.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use cad_evals::advantage::report;
use serde_json::{json, Value};

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadai-advantage-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn task(name: &str, backend: &str, pass: bool, usage: [u64; 4]) -> Value {
    let [input, output, turns, wall] = usage;
    json!({
        "task": name, "backend": backend,
        "valid": true, "volume": pass, "bbox": true, "face_types": true,
        "input_tokens": input, "output_tokens": output, "turns": turns, "wall_ms": wall,
        "source": "", "error": null,
    })
}

/// Fixture runs:
/// - 2026-01-01 tasks: cube on both sides; bolt cadai only (skipped).
/// - 2026-01-02-0930 tasks: cube on both sides.
/// - 2026-01-02-0930 ModelMania: 2001 on both sides (phase1 official, phase2 community, with the
///   input/output split); 2002 cadai only (skipped); 2003 on both sides in the old format
///   (no tier, total tokens only, phase2 unscored).
fn fixture(name: &str) -> PathBuf {
    let dir = dir(name);
    let write = |file: &str, value: Value| fs::write(dir.join(file), value.to_string()).unwrap();
    write(
        "2026-01-01.json",
        json!([
            task("cube", "cadai", true, [100, 10, 2, 1000]),
            task("cube", "build123d", true, [200, 20, 4, 3000]),
            task("bolt", "cadai", false, [300, 30, 3, 2000]),
        ]),
    );
    write(
        "2026-01-02-0930.json",
        json!([
            task("cube", "cadai", false, [50, 5, 1, 500]),
            task("cube", "build123d", true, [100, 10, 1, 1000]),
        ]),
    );
    let year = |passed: Value, tier: Option<Value>, report: Value, wall: u64| {
        let mut row = json!({"passed": passed, "wall_ms": wall, "report": report});
        if let Some(tier) = tier {
            row["tier"] = tier;
        }
        row
    };
    let tiers = json!(["official", "community"]);
    let split = |input: u64, output: u64, turns: u64| {
        json!({"tokens": input + output, "input_tokens": input, "output_tokens": output,
               "turns": turns, "error": null, "phase1": null, "phase2": null})
    };
    let total = |tokens: u64, turns: u64| json!({"tokens": tokens, "turns": turns, "error": null, "phase1": null, "phase2": null});
    write(
        "modelmania-2026-01-02-0930.json",
        json!({
            "cadai": {"summary": "", "years": {
                "2001": year(json!([true, false]), Some(tiers.clone()), split(900, 100, 5), 10000),
                "2002": year(json!([true, null]), Some(json!(["official", null])), split(1, 1, 1), 1),
                "2003": year(json!([false, null]), None, total(400, 2), 4000),
            }},
            "build123d": {"summary": "", "years": {
                "2001": year(json!([true, true]), Some(tiers), split(1800, 200, 10), 20000),
                "2003": year(json!([true, null]), None, total(800, 2), 2000),
            }},
        }),
    );
    // Not result files: ignored.
    write("cursor.json", json!({"all": 3}));
    write("advantage.json", json!({"stale": true}));
    write("notes.json", json!([1, 2]));
    dir
}

/// The fixture runs predate T147: no row has `tool_calls`, so its sums and ratios are null.
fn side(passed: u64, scored: u64, costs: [Option<u64>; 5]) -> Value {
    let [input, output, tokens, turns, wall] = costs;
    json!({
        "passed": passed, "scored": scored,
        "input_tokens": input, "output_tokens": output, "tokens": tokens,
        "turns": turns, "tool_calls": null, "wall_ms": wall,
    })
}

fn ratio(success: Option<f64>, costs: [Option<f64>; 5]) -> Value {
    let [input, output, tokens, turns, wall] = costs;
    json!({
        "success": success, "input_tokens": input, "output_tokens": output, "tokens": tokens,
        "turns": turns, "tool_calls": null, "wall_ms": wall,
    })
}

fn entry(pairs: u64, cadai: Value, build123d: Value, ratio: Value) -> Value {
    json!({"pairs": pairs, "cadai": cadai, "build123d": build123d, "ratio": ratio})
}

/// The two cube pairs: cadai 100+50 input, 10+5 output, 2+1 turns, 1000+500 ms, 1 of 2 passed;
/// build123d 200+100, 20+10, 4+1, 3000+1000 ms, 2 of 2 passed.
fn cube() -> Value {
    entry(
        2,
        side(1, 2, [Some(150), Some(15), Some(165), Some(3), Some(1500)]),
        side(2, 2, [Some(300), Some(30), Some(330), Some(5), Some(4000)]),
        ratio(
            Some(0.5),
            [Some(0.5), Some(0.5), Some(0.5), Some(0.6), Some(0.375)],
        ),
    )
}

/// The 2001 session pair costs: 900/1800 input, 100/200 output, 5/10 turns, 10000/20000 ms.
fn y2001(cadai_passed: u64) -> Value {
    entry(
        1,
        side(
            cadai_passed,
            1,
            [Some(900), Some(100), Some(1000), Some(5), Some(10000)],
        ),
        side(
            1,
            1,
            [Some(1800), Some(200), Some(2000), Some(10), Some(20000)],
        ),
        ratio(
            Some(cadai_passed as f64),
            [Some(0.5), Some(0.5), Some(0.5), Some(0.5), Some(0.5)],
        ),
    )
}

/// The 2003 pair: no input/output split, tokens 400/800, turns 2/2, 4000/2000 ms.
fn y2003() -> Value {
    entry(
        1,
        side(0, 1, [None, None, Some(400), Some(2), Some(4000)]),
        side(1, 1, [None, None, Some(800), Some(2), Some(2000)]),
        ratio(Some(0.0), [None, None, Some(0.5), Some(1.0), Some(2.0)]),
    )
}

fn unit(suite: &str, name: &str, tier: Option<&str>, entry: Value) -> Value {
    let mut unit = json!({"suite": suite, "unit": name, "tier": tier});
    unit.as_object_mut()
        .unwrap()
        .extend(entry.as_object().unwrap().clone());
    unit
}

#[test]
fn fixture_report_values() {
    let dir = fixture("values");
    let (json, _) = report(&dir).unwrap();
    assert_eq!(json["runs"], json!(["2026-01-01", "2026-01-02-0930"]));
    assert_eq!(
        json["skipped"],
        json!([
            {"run": "2026-01-01", "suite": "tasks", "unit": "bolt", "missing": "build123d"},
            {"run": "2026-01-02-0930", "suite": "modelmania", "unit": "2002", "missing": "build123d"},
        ])
    );
    assert_eq!(
        json["units"],
        json!([
            unit("modelmania", "2001 phase1", Some("official"), y2001(1)),
            unit("modelmania", "2001 phase2", Some("community"), y2001(0)),
            unit("modelmania", "2003 phase1", None, y2003()),
            unit("tasks", "cube", None, cube()),
        ])
    );
    let group = |name: &str, entry: Value| {
        let mut group = json!({"group": name});
        group
            .as_object_mut()
            .unwrap()
            .extend(entry.as_object().unwrap().clone());
        group
    };
    // ModelMania: sessions 2001 + 2003; 1 of 3 phases passed for cadai, 3 of 3 for build123d.
    let mania = entry(
        2,
        side(
            1,
            3,
            [Some(900), Some(100), Some(1400), Some(7), Some(14000)],
        ),
        side(
            3,
            3,
            [Some(1800), Some(200), Some(2800), Some(12), Some(22000)],
        ),
        ratio(
            Some(1.0 / 3.0),
            [
                Some(0.5),
                Some(0.5),
                Some(0.5),
                Some(7.0 / 12.0),
                Some(14000.0 / 22000.0),
            ],
        ),
    );
    // All: 2 cube pairs + 2001 + 2003. Success 2 of 5 vs 5 of 5. Input/output only where both
    // sides have the split (cube pairs and 2001): 1050/2100, 115/230.
    let all = entry(
        4,
        side(
            2,
            5,
            [Some(1050), Some(115), Some(1565), Some(10), Some(15500)],
        ),
        side(
            5,
            5,
            [Some(2100), Some(230), Some(3130), Some(17), Some(26000)],
        ),
        ratio(
            Some(0.4),
            [
                Some(0.5),
                Some(0.5),
                Some(0.5),
                Some(10.0 / 17.0),
                Some(15500.0 / 26000.0),
            ],
        ),
    );
    assert_eq!(
        json["groups"],
        json!([
            group("tasks", cube()),
            group("modelmania", mania),
            group("modelmania official", y2001(1)),
            group("modelmania community", y2001(0)),
            group("modelmania untiered", y2003()),
            group("all", all),
        ])
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn markdown_lists_worst_units_first() {
    let dir = fixture("markdown");
    let (_, md) = report(&dir).unwrap();
    // Success ratio ascending (2001 phase2 and 2003 phase1 at 0, tie broken by token ratio
    // 0.5 = 0.5, then by name), then cube 0.5, then 2001 phase1 1.0.
    let order: Vec<usize> = [
        "| modelmania 2001 phase2 ",
        "| modelmania 2003 phase1 ",
        "| tasks cube ",
        "| modelmania 2001 phase1 ",
    ]
    .iter()
    .map(|row| {
        md.find(row)
            .unwrap_or_else(|| panic!("{row} missing:\n{md}"))
    })
    .collect();
    assert!(
        order.windows(2).all(|w| w[0] < w[1]),
        "order {order:?}:\n{md}"
    );
    for text in [
        "2026-01-01",
        "2026-01-02-0930",
        "bolt",
        "2002",
        "modelmania official",
    ] {
        assert!(md.contains(text), "{text} missing:\n{md}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn bin_writes_both_files() {
    let dir = fixture("bin");
    let out = Command::new(env!("CARGO_BIN_EXE_advantage"))
        .arg(&dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
    let (json, md) = report(&dir).unwrap();
    let written: Value =
        serde_json::from_slice(&fs::read(dir.join("advantage.json")).unwrap()).unwrap();
    assert_eq!(written, json);
    assert_eq!(fs::read_to_string(dir.join("advantage.md")).unwrap(), md);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unsolved_units_are_not_listed_as_best() {
    // Review finding: a unit that neither backend solves is not a cadai win. Here `hard`
    // (0/1 vs 0/1, cadai 2× the tokens) must come before `easy` (1/1 vs 1/1, equal tokens).
    let dir = dir("unsolved");
    let rows = json!([
        task("easy", "cadai", true, [100, 0, 1, 10]),
        task("easy", "build123d", true, [100, 0, 1, 10]),
        task("hard", "cadai", false, [200, 0, 1, 10]),
        task("hard", "build123d", false, [100, 0, 1, 10]),
    ]);
    fs::write(dir.join("2026-01-01.json"), rows.to_string()).unwrap();
    let (json, md) = report(&dir).unwrap();
    let hard = md.find("| tasks hard ").expect("hard row");
    let easy = md.find("| tasks easy ").expect("easy row");
    assert!(hard < easy, "{md}");
    // The success ratio itself stays undefined (0 / 0).
    assert_eq!(json["units"][1]["ratio"]["success"], Value::Null);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn tool_calls_compare_like_the_other_costs() {
    // T147. Tasks: cube 4 vs 8 tool calls, bolt 6 vs none (an older row: not compared).
    // ModelMania 2001: 3 vs 12; 2002: a usage error on the cadai side (turns 0, tool_calls
    // null): not compared.
    let dir = dir("tool-calls");
    let with = |mut row: Value, calls: Option<u64>| {
        if let Some(calls) = calls {
            row["tool_calls"] = json!(calls);
        }
        row
    };
    let rows = json!([
        with(task("cube", "cadai", true, [100, 10, 1, 10]), Some(4)),
        with(task("cube", "build123d", true, [100, 10, 1, 10]), Some(8)),
        with(task("bolt", "cadai", true, [100, 10, 1, 10]), Some(6)),
        with(task("bolt", "build123d", true, [100, 10, 1, 10]), None),
    ]);
    fs::write(dir.join("2026-01-01.json"), rows.to_string()).unwrap();
    let report_of = |tokens: u64, turns: u64, calls: Value| {
        json!({"tokens": tokens, "input_tokens": tokens, "output_tokens": 0, "turns": turns,
               "tool_calls": calls, "error": null, "phase1": null, "phase2": null})
    };
    let year = |report: Value| json!({"passed": [true, null], "wall_ms": 10, "report": report});
    let mania = json!({
        "cadai": {"summary": "", "years": {
            "2001": year(report_of(100, 1, json!(3))),
            "2002": year(report_of(0, 0, Value::Null)),
        }},
        "build123d": {"summary": "", "years": {
            "2001": year(report_of(100, 1, json!(12))),
            "2002": year(report_of(100, 1, json!(5))),
        }},
    });
    fs::write(dir.join("modelmania-2026-01-01.json"), mania.to_string()).unwrap();
    let (json, md) = report(&dir).unwrap();
    let group = |name: &str| {
        json["groups"]
            .as_array()
            .unwrap()
            .iter()
            .find(|g| g["group"] == name)
            .unwrap_or_else(|| panic!("{name} missing: {json}"))
            .clone()
    };
    let tasks = group("tasks");
    assert_eq!(tasks["cadai"]["tool_calls"], 4, "{tasks}");
    assert_eq!(tasks["build123d"]["tool_calls"], 8, "{tasks}");
    assert_eq!(tasks["ratio"]["tool_calls"], 0.5, "{tasks}");
    let mania = group("modelmania");
    assert_eq!(mania["cadai"]["tool_calls"], 3, "{mania}");
    assert_eq!(mania["build123d"]["tool_calls"], 12, "{mania}");
    assert_eq!(mania["ratio"]["tool_calls"], 0.25, "{mania}");
    // All: (4 + 3) / (8 + 12).
    assert_eq!(group("all")["ratio"]["tool_calls"], 7.0 / 20.0);
    let bolt = json["units"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["unit"] == "bolt")
        .unwrap();
    assert_eq!(bolt["ratio"]["tool_calls"], Value::Null, "{bolt}");
    // Markdown: a "tool calls" column after "turns"; the tasks row shows 0.50 there.
    assert!(
        md.contains("| tokens | turns | tool calls | wall |"),
        "{md}"
    );
    assert!(
        md.contains("| tasks | 2 | 2/2 | 2/2 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 0.50 | 1.00 |"),
        "{md}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn empty_dir_is_a_clear_error() {
    let dir = dir("empty");
    fs::write(dir.join("cursor.json"), "{}").unwrap();
    let error = report(&dir).unwrap_err();
    assert!(error.contains(&dir.display().to_string()), "{error}");
    assert!(
        error.contains("modelmania-<stamp>.json") && error.contains("scripts/bench.sh"),
        "{error}"
    );
    let out = Command::new(env!("CARGO_BIN_EXE_advantage"))
        .arg(&dir)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("scripts/bench.sh"),
        "{out:?}"
    );
    assert!(!dir.join("advantage.md").exists());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn malformed_result_file_names_the_file() {
    let dir = dir("malformed");
    fs::write(dir.join("2026-01-03.json"), r#"[{"task": "cube"}]"#).unwrap();
    let error = report(&dir).unwrap_err();
    assert!(error.contains("2026-01-03.json"), "{error}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rows_of_other_backends_are_left_out() {
    // T160: a run with a text-to-cad row reports the same cadai vs build123d numbers as the
    // run without it. T165 adds the text-to-cad pair in `others` and after the build123d
    // sections of the Markdown.
    let pair = [
        task("cube", "cadai", true, [100, 10, 2, 1000]),
        task("cube", "build123d", true, [200, 20, 4, 3000]),
    ];
    let without = dir("other-without");
    fs::write(without.join("2026-01-01.json"), json!(pair).to_string()).unwrap();
    let with = dir("other-with");
    let mut rows = pair.to_vec();
    rows.push(task("cube", "text-to-cad", false, [50, 5, 1, 500]));
    fs::write(with.join("2026-01-01.json"), json!(rows).to_string()).unwrap();
    let (json_with, md_with) = report(&with).unwrap();
    let (json_without, md_without) = report(&without).unwrap();
    for key in ["runs", "skipped", "units", "groups"] {
        assert_eq!(json_with[key], json_without[key], "{key}");
    }
    assert!(md_with.starts_with(&md_without), "{md_with}");
    fs::remove_dir_all(with).unwrap();
    fs::remove_dir_all(without).unwrap();
}
