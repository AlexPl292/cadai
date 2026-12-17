//! T004 acceptance checks: golden part eval harness.
//!
//! Provenance of expected values:
//! - Part metrics: `evals/parts/<name>/expected.json`, written by `scripts/regen-expected.sh`
//!   from `oracle.py` (build123d 0.14.0). Cross-checked analytically: plate volume
//!   4000 − 2·π·3²·5; bushing volume π(12²·4 + 6²·16 − 3²·20) = 972π, area 678π.
//! - Comparison checks below use synthetic metrics; the expected verdicts follow from the
//!   stated tolerances (analytic).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use cad_evals::{compare, report_line, run_suite, Expected, PartOutcome, TOLERANCES};
use cad_kernel::{BBox, FaceTypeCounts, Metrics};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn parts_root() -> PathBuf {
    repo().join("evals/parts")
}

/// Metrics of a 2 × 3 × 4 box at the origin (analytic: V = 24, A = 52, 6 planes,
/// 12 edges, 8 vertices).
fn box_metrics() -> Metrics {
    Metrics {
        valid: true,
        volume: 24.0,
        area: 52.0,
        bbox: BBox {
            min: [0.0, 0.0, 0.0],
            max: [2.0, 3.0, 4.0],
        },
        solids: 1,
        faces: 6,
        edges: 12,
        vertices: 8,
        face_types: FaceTypeCounts {
            plane: 6,
            ..Default::default()
        },
    }
}

const BOX_JSON: &str = r#"{
  "volume": 24.0,
  "area": 52.0,
  "bbox": {"min": [0.0, 0.0, 0.0], "max": [2.0, 3.0, 4.0]},
  "face_count": 6,
  "edge_count": 12,
  "vertex_count": 8,
  "is_valid": true,
  "face_types": {"PLANE": 6}
}"#;

fn box_expected() -> Expected {
    Expected::from_json(BOX_JSON).expect("box json parses")
}

fn assert_one_mismatch(problems: &[String], words: &[&str]) {
    assert_eq!(
        problems.len(),
        1,
        "expected exactly one mismatch: {problems:?}"
    );
    for w in words {
        assert!(
            problems[0].contains(w),
            "mismatch must contain {w:?}: {}",
            problems[0]
        );
    }
}

// ---------- expected.json parsing ----------

#[test]
fn parses_oracle_output() {
    let e = box_expected();
    assert_eq!(e.volume, 24.0);
    assert_eq!(e.area, 52.0);
    assert_eq!(e.bbox.max, [2.0, 3.0, 4.0]);
    assert_eq!((e.face_count, e.edge_count, e.vertex_count), (6, 12, 8));
    assert!(e.is_valid);
    assert_eq!(e.face_types, BTreeMap::from([("PLANE".to_string(), 6)]));
}

#[test]
fn missing_key_is_named() {
    let text = BOX_JSON.replace("\"edge_count\": 12,", "");
    let err = Expected::from_json(&text).expect_err("missing key must be an error");
    assert!(err.contains("edge_count"), "error must name the key: {err}");
}

#[test]
fn invalid_json_is_an_error() {
    let err = Expected::from_json("{ not json").expect_err("invalid JSON must be an error");
    assert!(!err.is_empty());
}

// ---------- comparison with tolerances ----------

#[test]
fn identical_metrics_match() {
    assert!(compare(&box_metrics(), &box_expected(), &TOLERANCES).is_empty());
}

#[test]
fn volume_within_relative_tolerance_matches() {
    let mut m = box_metrics();
    m.volume = 24.0 * (1.0 + 0.5 * TOLERANCES.volume_rel);
    assert!(compare(&m, &box_expected(), &TOLERANCES).is_empty());
}

#[test]
fn volume_outside_relative_tolerance_fails() {
    let mut m = box_metrics();
    m.volume = 24.0 * (1.0 + 2.0 * TOLERANCES.volume_rel);
    assert_one_mismatch(
        &compare(&m, &box_expected(), &TOLERANCES),
        &["volume", "24"],
    );
}

#[test]
fn area_outside_relative_tolerance_fails() {
    let mut m = box_metrics();
    m.area = 52.0 * (1.0 - 2.0 * TOLERANCES.area_rel);
    assert_one_mismatch(&compare(&m, &box_expected(), &TOLERANCES), &["area", "52"]);
}

#[test]
fn bbox_uses_absolute_tolerance() {
    let mut m = box_metrics();
    m.bbox.min[0] = 0.5 * TOLERANCES.bbox_abs; // expected 0: relative tolerance would fail
    assert!(compare(&m, &box_expected(), &TOLERANCES).is_empty());
    m.bbox.max[1] = 3.0 + 2.0 * TOLERANCES.bbox_abs;
    assert_one_mismatch(
        &compare(&m, &box_expected(), &TOLERANCES),
        &["bbox", "max", "3"],
    );
}

#[test]
fn counts_must_match_exactly() {
    let mut m = box_metrics();
    m.edges = 13;
    assert_one_mismatch(
        &compare(&m, &box_expected(), &TOLERANCES),
        &["edge", "13", "12"],
    );
    let mut m = box_metrics();
    m.faces = 7;
    m.face_types.plane = 7;
    let problems = compare(&m, &box_expected(), &TOLERANCES);
    assert!(
        problems.iter().any(|p| p.contains("face_count")),
        "{problems:?}"
    );
    assert!(problems.iter().any(|p| p.contains("PLANE")), "{problems:?}");
}

#[test]
fn face_types_map_to_build123d_names() {
    // A cylinder: 2 planes + 1 cylindrical face (analytic).
    let mut m = box_metrics();
    m.faces = 3;
    m.face_types = FaceTypeCounts {
        plane: 2,
        cylinder: 1,
        ..Default::default()
    };
    let mut e = box_expected();
    e.face_count = 3;
    e.face_types = BTreeMap::from([("PLANE".to_string(), 2), ("CYLINDER".to_string(), 1)]);
    assert!(compare(&m, &e, &TOLERANCES).is_empty());

    // build123d reports BSPLINE and BEZIER separately; cadai counts both as spline.
    m.face_types = FaceTypeCounts {
        plane: 2,
        spline: 1,
        ..Default::default()
    };
    e.face_types = BTreeMap::from([("PLANE".to_string(), 2), ("BSPLINE".to_string(), 1)]);
    assert!(compare(&m, &e, &TOLERANCES).is_empty());

    // Surfaces without a dedicated counter (REVOLUTION, EXTRUSION, OFFSET, ...) are `other`.
    m.face_types = FaceTypeCounts {
        plane: 2,
        other: 1,
        ..Default::default()
    };
    e.face_types = BTreeMap::from([("PLANE".to_string(), 2), ("REVOLUTION".to_string(), 1)]);
    assert!(compare(&m, &e, &TOLERANCES).is_empty());
}

#[test]
fn invalid_shape_fails() {
    let mut m = box_metrics();
    m.valid = false;
    assert_one_mismatch(&compare(&m, &box_expected(), &TOLERANCES), &["valid"]);
}

// ---------- report format ----------

#[test]
fn passing_part_is_one_line() {
    let line = report_line("plate", &Ok(box_metrics()));
    assert!(!line.trim_end().contains('\n'), "one line only: {line:?}");
    assert!(line.contains("plate") && line.contains("ok"), "{line:?}");
    assert!(line.len() <= 100, "compact line: {line:?}");
}

#[test]
fn failing_part_lists_details() {
    let outcome: PartOutcome = Err(vec!["volume: a".into(), "edge_count: b".into()]);
    let text = report_line("plate", &outcome);
    let lines: Vec<&str> = text.trim_end().lines().collect();
    assert_eq!(lines.len(), 3, "FAIL line + one line per problem: {text:?}");
    assert!(lines[0].contains("FAIL") && lines[0].contains("plate"));
    assert!(lines[1].starts_with(' ') && lines[1].contains("volume: a"));
    assert!(lines[2].starts_with(' ') && lines[2].contains("edge_count: b"));
}

// ---------- the real suite ----------

#[test]
fn every_part_dir_has_model_oracle_expected() {
    let mut n = 0;
    for entry in fs::read_dir(parts_root()).unwrap() {
        let dir = entry.unwrap().path();
        if !dir.is_dir() {
            continue;
        }
        n += 1;
        for f in ["model.cad", "oracle.py", "expected.json"] {
            assert!(dir.join(f).is_file(), "{} lacks {f}", dir.display());
        }
        assert!(
            !dir.join("model.rs").exists(),
            "{}: models are .cad files now; remove model.rs",
            dir.display()
        );
    }
    assert!(n >= 3, "the suite starts with at least 3 parts, found {n}");
}

#[test]
fn no_rust_model_registry() {
    assert!(
        !repo().join("evals/src/parts.rs").exists(),
        "the runner finds models by directory; evals/src/parts.rs must not exist"
    );
}

#[test]
fn suite_passes() {
    let report = run_suite(&parts_root());
    assert!(report.parts.len() >= 3, "{report:?}");
    assert!(report.ok(), "\n{}", report.render());
    let text = report.render();
    // One line per part plus one summary line.
    assert_eq!(
        text.trim_end().lines().count(),
        report.parts.len() + 1,
        "{text}"
    );
}

#[test]
fn the_t004_parts_run_from_cad_files() {
    let report = run_suite(&parts_root());
    for name in ["flanged_bushing", "plate_with_holes", "rounded_block"] {
        let outcome = report.parts.iter().find(|(n, _)| n == name).map(|(_, o)| o);
        assert!(
            matches!(outcome, Some(Ok(_))),
            "{name} must pass from model.cad: {outcome:?}"
        );
    }
}

// ---------- failure detection on a scratch copy ----------

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cad-evals-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn copy_part(src: &str, dst_root: &Path) {
    let dst = dst_root.join(src);
    fs::create_dir_all(&dst).unwrap();
    for f in ["model.cad", "oracle.py", "expected.json"] {
        fs::copy(parts_root().join(src).join(f), dst.join(f)).unwrap();
    }
}

fn write_model(root: &Path, part: &str, src: &str) {
    fs::write(root.join(part).join("model.cad"), src).unwrap();
}

fn failures(report: &cad_evals::SuiteReport) -> Vec<String> {
    report
        .parts
        .iter()
        .filter_map(|(n, o)| o.as_ref().err().map(|e| format!("{n}: {}", e.join("; "))))
        .collect()
}

#[test]
fn wrong_expected_value_fails_the_suite() {
    let root = scratch("wrong");
    copy_part("plate_with_holes", &root);
    let path = root.join("plate_with_holes/expected.json");
    let text = fs::read_to_string(&path).unwrap();
    let mut json: serde_json::Value = serde_json::from_str(&text).unwrap();
    json["volume"] = serde_json::json!(4000.0); // the plate without its holes
    fs::write(&path, json.to_string()).unwrap();

    let report = run_suite(&root);
    assert!(!report.ok());
    let f = failures(&report);
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(f[0].contains("volume") && f[0].contains("4000"), "{f:?}");
    assert!(report.render().contains("FAIL"));
}

#[test]
fn wrong_model_fails_the_suite() {
    // The plate without its holes: volume 40·20·5 = 4000 ≠ expected 4000 − 90π (analytic).
    let root = scratch("wrongmodel");
    copy_part("plate_with_holes", &root);
    write_model(&root, "plate_with_holes", "result = box(40, 20, 5)\n");
    let report = run_suite(&root);
    let f = failures(&report);
    assert!(f.len() == 1 && f[0].contains("volume"), "{f:?}");
}

#[test]
fn missing_expected_json_is_named() {
    let root = scratch("missing");
    copy_part("plate_with_holes", &root);
    fs::remove_file(root.join("plate_with_holes/expected.json")).unwrap();
    let report = run_suite(&root);
    assert!(!report.ok());
    let f = failures(&report);
    assert!(f.len() == 1 && f[0].contains("expected.json"), "{f:?}");
}

#[test]
fn part_dir_without_model_cad_fails() {
    let root = scratch("nomodel");
    copy_part("plate_with_holes", &root);
    copy_part("rounded_block", &root);
    fs::remove_file(root.join("rounded_block/model.cad")).unwrap();
    let report = run_suite(&root);
    assert!(!report.ok());
    let f = failures(&report);
    assert!(
        f.len() == 1 && f[0].starts_with("rounded_block") && f[0].contains("model.cad"),
        "{f:?}"
    );
}

/// Position of the first problem as `model.cad:LINE:COL`.
fn assert_position(f: &str, line: usize, col: usize) {
    let want = format!("model.cad:{line}:{col}");
    assert!(f.contains(&want), "report must contain {want:?}: {f}");
}

#[test]
fn syntax_error_reports_line_and_col() {
    // Line 3 `result = box(40, 20 5)`: the `5` at column 21 follows `20` without a comma.
    let root = scratch("syntax");
    copy_part("plate_with_holes", &root);
    copy_part("rounded_block", &root);
    write_model(
        &root,
        "plate_with_holes",
        "# broken plate\nhole = cylinder(3, 5)\nresult = box(40, 20 5)\n",
    );
    let report = run_suite(&root);
    let f = failures(&report);
    assert!(
        f.len() == 1 && f[0].starts_with("plate_with_holes"),
        "{f:?}"
    );
    assert_position(&f[0], 3, 21);
    // The other part still runs and passes.
    let block = report.parts.iter().find(|(n, _)| n == "rounded_block");
    assert!(matches!(block, Some((_, Ok(_)))), "{report:?}");
    assert!(report.render().contains("model.cad:3:21"));
}

#[test]
fn unknown_name_reports_line_and_col() {
    // Line 2 `result = plate - hoel`: the name `hoel` starts at column 18.
    let root = scratch("unknown");
    copy_part("plate_with_holes", &root);
    write_model(
        &root,
        "plate_with_holes",
        "plate = box(40, 20, 5)\nresult = plate - hoel\n",
    );
    let f = failures(&run_suite(&root));
    assert!(f.len() == 1 && f[0].contains("hoel"), "{f:?}");
    assert_position(&f[0], 2, 18);
}

#[test]
fn kernel_error_in_model_is_reported_not_panicked() {
    // Disjoint boxes: their intersection is empty, a kernel error. `&` is at line 2, col 12.
    let root = scratch("modelerr");
    copy_part("plate_with_holes", &root);
    write_model(
        &root,
        "plate_with_holes",
        "a = box(1, 1, 1)\nresult = a & a.move(5, 0, 0)\n",
    );
    let f = failures(&run_suite(&root));
    assert!(f.len() == 1 && f[0].contains("intersection"), "{f:?}");
    assert_position(&f[0], 2, 12);
}

#[test]
fn empty_suite_is_not_ok() {
    let root = scratch("empty");
    let report = run_suite(&root);
    assert!(!report.ok(), "a suite with no parts must not pass");
}

// ---------- scripts ----------

#[test]
fn gate_runs_the_suite() {
    let gate = fs::read_to_string(repo().join("scripts/gate.sh")).unwrap();
    assert!(
        gate.lines()
            .any(|l| !l.trim_start().starts_with('#') && l.contains("-p cad-evals")),
        "scripts/gate.sh must run the eval suite (cargo run -p cad-evals)"
    );
}

#[test]
fn regen_script_uses_only_the_oracle() {
    let path = repo().join("scripts/regen-expected.sh");
    let text = fs::read_to_string(&path).expect("scripts/regen-expected.sh exists");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&path).unwrap().permissions().mode();
        assert!(mode & 0o111 != 0, "regen-expected.sh must be executable");
    }
    let code: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect();
    let code = code.join("\n");
    assert!(code.contains("oracle/measure.py"), "must call the oracle");
    assert!(
        code.contains("oracle.py"),
        "must read each part's oracle.py"
    );
    assert!(
        !code.contains("cargo")
            && !code.contains("cad-evals")
            && !code.contains("model.rs")
            && !code.contains("model.cad"),
        "expected values must never come from cadai"
    );
}

#[test]
fn missing_expected_json_points_to_regen_script() {
    let root = scratch("missing-hint");
    copy_part("plate_with_holes", &root);
    fs::remove_file(root.join("plate_with_holes/expected.json")).unwrap();
    let report = run_suite(&root);
    let f = failures(&report);
    assert!(
        f.len() == 1 && f[0].contains("scripts/regen-expected.sh"),
        "{f:?}"
    );
}

#[test]
fn readme_describes_the_cad_layout() {
    let text = fs::read_to_string(repo().join("evals/README.md")).unwrap();
    assert!(text.contains("model.cad"), "README must describe model.cad");
    assert!(
        !text.contains("model.rs") && !text.contains("parts.rs"),
        "README must not describe the Rust model registry"
    );
}
