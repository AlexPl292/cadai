//! T154: the snap-fit box task scores two parts against the oracle (build123d,
//! `evals/parts/snapfit_{box,lid}/oracle.py`). Volumes are cross-checked with the closed forms
//! written beside each oracle; the box size with ModelRift's published 54.8 × 30.8 × 25.0 mm.

use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use cad_evals::{load_parts, load_reference, score_solid, SolidMeasurement};

fn reference() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../bench/tasks/snapfit_box/reference.json")
}

fn parts() -> Vec<(String, SolidMeasurement)> {
    load_parts(&reference())
        .unwrap()
        .expect("snapfit_box is a multi-part task")
}

#[test]
fn parts_follow_the_closed_forms() {
    let parts = parts();
    let names: Vec<_> = parts.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["box", "lid"]);
    // box: 54.8*30.8*25 - 50.8*26.8*23 - 9.5*3.5*2 - 2*10.4*1.4*0.5
    //      + 4*(pi*2.5^2*5 - pi*0.8^2*4) = 10801.82 + 114.76*pi
    // lid: 54.8*30.8*2 + (50.4*26.4 - 48*24)*4 + 2*0.25*10 - 5*2*20*2 = 3694.92
    for ((name, m), formula) in parts.iter().zip([10801.82 + 114.76 * PI, 3694.92]) {
        assert!(
            ((m.volume - formula) / formula).abs() < 1e-12,
            "{name}: oracle {} vs formula {formula}",
            m.volume
        );
    }
    let size = |m: &SolidMeasurement| -> Vec<f64> {
        (0..3)
            .map(|i| m.bbox.max[i] - m.bbox.min[i])
            .map(|d| (d * 1e9).round() / 1e9)
            .collect()
    };
    assert_eq!(size(&parts[0].1), [54.8, 30.8, 25.0], "blog box size");
    assert_eq!(size(&parts[1].1), [54.8, 30.8, 6.0], "lid: plate 2 + lip 4");
    assert_eq!(
        parts[0].1.face_types["CYLINDER"], 8,
        "4 posts + 4 pilot holes"
    );
}

#[test]
fn a_missing_post_or_slot_fails_the_volume_score() {
    // The blog's silent errors: a deleted post, a missing vent slot. Each removes an analytic
    // volume far above the 1e-6 relative tolerance; bbox and the rest stay as in the oracle.
    let parts = parts();
    let post = PI * 2.5 * 2.5 * 5.0 - PI * 0.8 * 0.8 * 4.0;
    let slot = 2.0 * 20.0 * 2.0;
    for ((name, m), lost, sign) in [(&parts[0], post, -1.0), (&parts[1], slot, 1.0)] {
        let mut wrong = m.clone();
        wrong.volume += sign * lost;
        let score = score_solid(true, &wrong, m).unwrap();
        assert!(!score.volume, "{name}: {lost} mm³ off must fail");
        assert!(score.bbox, "{name}");
        let same = score_solid(true, m, m).unwrap();
        assert!(same.volume && same.bbox && same.face_types, "{name}");
    }
}

#[test]
fn single_part_references_have_no_parts() {
    let bracket = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../bench/tasks/l_bracket_countersunk/reference.json");
    assert!(load_parts(&bracket).unwrap().is_none());
    assert!(load_reference(&bracket).is_ok());
}

#[test]
fn malformed_parts_name_the_problem() {
    let dir = std::env::temp_dir().join(format!("cadai-parts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cube =
        r#"{"volume":1000,"bbox":{"min":[0,0,0],"max":[10,10,10]},"face_types":{"PLANE":6}}"#;
    std::fs::write(dir.join("cube.json"), cube).unwrap();
    for (text, needle) in [
        (r#"{"parts":[]}"#, "parts"),
        (r#"{"parts":[{"oracle":"cube.json"}]}"#, "name"),
        (r#"{"parts":[{"name":"a/b","oracle":"cube.json"}]}"#, "a/b"),
        (
            r#"{"parts":[{"name":"a","oracle":"cube.json"},{"name":"a","oracle":"cube.json"}]}"#,
            "\"a\"",
        ),
        (
            r#"{"parts":[{"name":"a","oracle":"none.json"}]}"#,
            "none.json",
        ),
    ] {
        let path = dir.join("reference.json");
        std::fs::write(&path, text).unwrap();
        let error = load_parts(&path).err().unwrap_or_else(|| panic!("{text}"));
        assert!(error.contains(needle), "{text}: {error}");
        assert!(
            error.contains("reference.json") || error.contains("none.json"),
            "{error}"
        );
    }
    std::fs::remove_dir_all(dir).unwrap();
}
