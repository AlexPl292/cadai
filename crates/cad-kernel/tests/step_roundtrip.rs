//! T143 acceptance checks: the STEP round-trip check re-reads an exported file and compares
//! validity, solid count, volume and bounding box with the exported shape.
//!
//! Tolerances (`cad_kernel::step_check`): volume 1e-6 relative, bbox 1e-6 of the largest box
//! side. Reason: STEP stores coordinates as decimal text with 15+ significant digits, so an
//! intact round trip changes a metric by far less than 1e-6; the checks below show that a
//! 0.01 mm change of a 30 mm side (3.3e-4 relative) is still caught.
//!
//! Provenance of the fixtures:
//! - `data/box_missing_face.step`: `cad export` of `box(10, 20, 30)`, with face `#338`
//!   removed from `CLOSED_SHELL #16` by hand. The file holds five of the six box faces, so
//!   it cannot re-read as the exported solid.
//! - Expected volumes are analytic: box volume = dx * dy * dz.

use std::path::{Path, PathBuf};

use cad_kernel::step_check::step_roundtrip;
use cad_kernel::{Kernel, OcctKernel};

const K: OcctKernel = OcctKernel;

/// Fresh empty directory for one test.
fn out_dir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadai-t143-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
}

#[test]
fn intact_round_trip_passes() {
    let d = out_dir("intact");
    let shape = K.make_box(10.0, 20.0, 30.0).unwrap();
    let path = d.join("box.step");
    K.export_step(&shape, &path).unwrap();
    step_roundtrip(&K, &shape, &path).unwrap();
}

#[test]
fn intact_round_trip_of_curved_part_passes() {
    let d = out_dir("curved");
    let block = K.make_box(40.0, 30.0, 20.0).unwrap();
    let hole = K.make_cylinder(5.0, 20.0).unwrap();
    let hole = K.translate(&hole, [20.0, 15.0, 0.0]).unwrap();
    let shape = K.difference(&block, &hole).unwrap();
    let path = d.join("plate.step");
    K.export_step(&shape, &path).unwrap();
    step_roundtrip(&K, &shape, &path).unwrap();
}

#[test]
fn changed_volume_and_bbox_are_reported_with_both_values() {
    let d = out_dir("changed");
    // Written: 10 x 20 x 30.01 (volume 6002). Compared with: 10 x 20 x 30 (volume 6000).
    let written = K.make_box(10.0, 20.0, 30.01).unwrap();
    let path = d.join("other.step");
    K.export_step(&written, &path).unwrap();
    let shape = K.make_box(10.0, 20.0, 30.0).unwrap();
    let err = step_roundtrip(&K, &shape, &path).unwrap_err().to_string();
    for part in ["other.step", "volume", "6000", "6002", "bbox", "30.01"] {
        assert!(err.contains(part), "missing `{part}` in: {err}");
    }
    assert!(
        !err.contains("solids"),
        "the solid count is the same, it must not be named: {err}"
    );
    assert!(err.contains("Hint"), "a hint for the agent: {err}");
}

#[test]
fn broken_step_fixture_is_reported() {
    let shape = K.make_box(10.0, 20.0, 30.0).unwrap();
    let path = data("box_missing_face.step");
    let err = step_roundtrip(&K, &shape, &path).unwrap_err().to_string();
    assert!(
        err.contains("box_missing_face.step"),
        "names the file: {err}"
    );
    assert!(
        err.contains("solid") || err.contains("not valid"),
        "names what differs (solid count or validity): {err}"
    );
}

#[test]
fn missing_file_is_an_error_not_a_panic() {
    let d = out_dir("missing");
    let shape = K.make_box(10.0, 20.0, 30.0).unwrap();
    let path = d.join("nothing.step");
    let err = step_roundtrip(&K, &shape, &path).unwrap_err().to_string();
    assert!(err.contains("nothing.step"), "{err}");
}
