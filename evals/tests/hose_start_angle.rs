//! T171: the face-type score of `hose_adapter_m24` accepts every thread start angle (the
//! prompt leaves it free). The accepted maps come from the build123d oracle at each whole
//! degree (`evals/parts/hose_adapter_m24/start_angles.py`, output `start_angles.json`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use cad_evals::bench::measure_cad;
use cad_evals::{load_reference, score_reference, SolidMeasurement};
use serde_json::Value;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn hose_reference() -> PathBuf {
    repo().join("bench/tasks/hose_adapter_m24/reference.json")
}

fn counts(pairs: &[(&str, usize)]) -> BTreeMap<String, usize> {
    pairs.iter().map(|(k, n)| (k.to_string(), *n)).collect()
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadai-t171-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// The oracle reference with other face-type counts.
fn reference_with(face_types: BTreeMap<String, usize>) -> SolidMeasurement {
    SolidMeasurement {
        face_types,
        ..load_reference(&hose_reference()).unwrap()
    }
}

fn accepted_maps() -> Vec<BTreeMap<String, usize>> {
    let path = repo().join("evals/parts/hose_adapter_m24/start_angles.json");
    let data: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    data["accepted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| serde_json::from_value(a["face_types"].clone()).unwrap())
        .collect()
}

#[test]
fn the_cadai_session_model_of_run_2026_12_20_1932_scores_face_types_true() {
    // The cadai source of the hose_adapter_m24 row in bench/results/2026-12-20-1932.json:
    // threaded_rod("M24x2", 12) with flange and barbs. Its start angle gives 6 crest pieces
    // (CYLINDER 17), the oracle at start 0 gives 8 (CYLINDER 18).
    let fixture = repo().join("evals/tests/fixtures/hose_adapter_cadai_2026-12-20-1932.cad");
    let measured = measure_cad(&fixture).unwrap();
    let dir = scratch("cadai");
    let file = dir.join("measure.json");
    fs::write(&file, serde_json::to_vec(&measured).unwrap()).unwrap();
    let actual = load_reference(&file).unwrap();
    let valid = measured["is_valid"] == true && measured["solids"] == 1;
    let score = score_reference(valid, &actual, &hose_reference()).unwrap();
    assert!(
        score.valid && score.volume && score.bbox,
        "{score:?} {measured}"
    );
    assert!(score.face_types, "{:?}", actual.face_types);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn every_oracle_start_angle_map_scores_true() {
    let maps = accepted_maps();
    // The sweep at 1 degree finds the start-0 map (8 crest pieces) and one with 6 crest pieces.
    assert!(maps.contains(&counts(&[
        ("BSPLINE", 2),
        ("CONE", 3),
        ("CYLINDER", 18),
        ("PLANE", 13)
    ])));
    assert!(maps.contains(&counts(&[
        ("BSPLINE", 2),
        ("CONE", 3),
        ("CYLINDER", 17),
        ("PLANE", 13)
    ])));
    for map in maps {
        let actual = reference_with(map.clone());
        let score = score_reference(true, &actual, &hose_reference()).unwrap();
        assert!(score.face_types, "{map:?}");
    }
}

#[test]
fn the_build123d_session_model_with_a_b_spline_crest_scores_false() {
    // The build123d source of the same run (fixture hose_adapter_build123d_2026-12-20-1932.py),
    // measured with oracle/measure.py: BSPLINE 3, CONE 3, CYLINDER 9, PLANE 13. It sweeps the
    // crest flat with the flanks: the crest band has the right geometry (area pi*24*12*0.25/2,
    // radius 12), but its surface is a B-spline, not an analytic cylinder. No start angle gives
    // that map; the exact face-type score counts surface types, so it stays false.
    let actual = reference_with(counts(&[
        ("BSPLINE", 3),
        ("CONE", 3),
        ("CYLINDER", 9),
        ("PLANE", 13),
    ]));
    let score = score_reference(true, &actual, &hose_reference()).unwrap();
    assert!(score.volume && score.bbox, "{score:?}");
    assert!(!score.face_types, "{score:?}");
}

#[test]
fn stacked_rings_without_b_spline_flanks_score_false() {
    // Six rings of the same section over Z 0..12 have the same volume and bbox; their flanks
    // are cones (two per ring), not B-spline helicoids.
    for map in accepted_maps() {
        let mut rings = map.clone();
        rings.remove("BSPLINE");
        *rings.entry("CONE".into()).or_default() += 12;
        let score =
            score_reference(true, &reference_with(rings.clone()), &hose_reference()).unwrap();
        assert!(!score.face_types, "{rings:?}");
    }
}

#[test]
fn a_task_without_accepted_maps_compares_face_types_exactly() {
    let path = repo().join("bench/tasks/flanged_bushing/reference.json");
    let reference = load_reference(&path).unwrap();
    let same = score_reference(true, &reference, &path).unwrap();
    assert!(same.face_types && same.volume && same.bbox, "{same:?}");
    let mut other = reference.clone();
    *other.face_types.entry("CYLINDER".into()).or_default() += 1;
    let score = score_reference(true, &other, &path).unwrap();
    assert!(!score.face_types, "{score:?}");
}

#[test]
fn a_broken_accepted_maps_link_is_a_clear_error() {
    let dir = scratch("broken");
    let oracle = repo().join("evals/parts/hose_adapter_m24/expected.json");
    fs::copy(oracle, dir.join("expected.json")).unwrap();
    let reference = dir.join("reference.json");
    let actual = load_reference(&hose_reference()).unwrap();

    fs::write(
        &reference,
        r#"{"oracle":"expected.json","face_types_any":"missing.json"}"#,
    )
    .unwrap();
    let err = score_reference(true, &actual, &reference).unwrap_err();
    assert!(err.contains("missing.json"), "{err}");

    fs::write(
        &reference,
        r#"{"oracle":"expected.json","face_types_any":"bad.json"}"#,
    )
    .unwrap();
    fs::write(
        dir.join("bad.json"),
        r#"{"accepted":[{"face_types":{"PLANE":-1}}]}"#,
    )
    .unwrap();
    let err = score_reference(true, &actual, &reference).unwrap_err();
    assert!(
        err.contains("bad.json") && err.contains("accepted"),
        "{err}"
    );
    fs::remove_dir_all(dir).unwrap();
}
