//! T076 acceptance checks: `symmetric=true` takes the total distance; `both=` is an error.
//!
//! Provenance of expected values: analytic.
//! - `rect(10, 10)` spans x, y ∈ [0, 10] on XY. Extruded 30 with the distance split half on
//!   each side: z ∈ [-15, 15], V = 10 · 10 · 30 = 3000.
//! - Error columns counted with `awk '{print index($0, "both")}'`.

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn assert_close(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "got {got}, expected {want}"
    );
}

fn assert_bbox(m: &Metrics, min: [f64; 3], max: [f64; 3]) {
    for i in 0..3 {
        assert!(
            (m.bbox.min[i] - min[i]).abs() < 1e-5 && (m.bbox.max[i] - max[i]).abs() < 1e-5,
            "bbox {:?}..{:?}, expected {min:?}..{max:?}",
            m.bbox.min,
            m.bbox.max
        );
    }
}

/// The error is at `both=` and says: no `both=`, `symmetric=true` takes the total distance.
fn assert_both_error(src: &str, line: usize, col: usize) {
    let e = err(src);
    assert_eq!((e.line, e.col), (line, col), "position of {e}");
    let text = e.to_string().to_lowercase();
    assert!(text.contains("both"), "{text}");
    assert!(text.contains("symmetric=true"), "{text}");
    assert!(text.contains("total"), "{text}");
    assert!(
        text.contains("2 ×") || text.contains("2 *") || text.contains("twice"),
        "error does not say to double the per-side distance: {text}"
    );
}

const BASE: &str = "b = extrude(rect(20, 20, center=true), 8)\n";

#[test]
fn symmetric_extrude_splits_the_total_distance() {
    let m = metrics("s = extrude(rect(10, 10), 30, symmetric=true)\n");
    assert_close(m.volume, 3000.0);
    assert_bbox(&m, [0.0, 0.0, -15.0], [10.0, 10.0, 15.0]);
}

#[test]
fn midplane_stays_an_alias_of_symmetric() {
    let m = metrics("s = extrude(rect(10, 10), 30, midplane=true)\n");
    assert_close(m.volume, 3000.0);
    assert_bbox(&m, [0.0, 0.0, -15.0], [10.0, 10.0, 15.0]);
}

#[test]
fn extrude_both_is_an_error_at_both() {
    assert_both_error("s = extrude(rect(10, 10), 30, both=true)\n", 1, 31);
}

#[test]
fn method_extrude_both_is_an_error_at_both() {
    assert_both_error("s = rect(10, 10).extrude(30, BOTH=true)\n", 1, 30);
}

#[test]
fn pad_both_is_an_error_at_both() {
    assert_both_error(
        &format!("{BASE}p = pad(b, rect(10, 10), 30, both=true)\n"),
        2,
        30,
    );
}

#[test]
fn pocket_both_is_an_error_at_both() {
    assert_both_error(
        &format!("{BASE}p = pocket(b, rect(10, 10, plane=XY.offset(4)), 4, both=true)\n"),
        2,
        52,
    );
}

#[test]
fn both_false_is_an_error_too() {
    assert_both_error("s = extrude(rect(10, 10), 30, both=false)\n", 1, 31);
}
