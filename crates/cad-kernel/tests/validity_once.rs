//! T163 acceptance checks (kernel part): each result runs `BRepCheck_Analyzer` once.
//!
//! The analyzer counter is global to the process, so this file holds one test: no other
//! test of this binary runs at the same time.
//!
//! Provenance of expected values: analytic.
//! - Plate 40 × 40 × 5 minus a cylinder r 2 through it: V = 8000 − π · 2² · 5 = 8000 − 20π.

use std::f64::consts::PI;

use cad_kernel::{analyzer_runs, Kernel, OcctKernel};

const K: OcctKernel = OcctKernel;

#[test]
fn metrics_and_is_valid_reuse_the_check_of_the_op() {
    // A primitive: `checked` validated it.
    let plate = K.make_box(40.0, 40.0, 5.0).unwrap();
    let before = analyzer_runs();
    assert!(K.metrics(&plate).unwrap().valid);
    assert!(K.is_valid(&plate).unwrap());
    assert_eq!(
        analyzer_runs(),
        before,
        "metrics/is_valid of a box ran the analyzer again"
    );

    // A boolean: `checked_or` validated it.
    let pin = K.make_cylinder(2.0, 20.0).unwrap();
    let pin = K.translate(&pin, [20.0, 20.0, -10.0]).unwrap();
    let cut = K.difference(&plate, &pin).unwrap();
    let before = analyzer_runs();
    let m = K.metrics(&cut).unwrap();
    assert!(K.is_valid(&cut).unwrap());
    assert_eq!(
        analyzer_runs(),
        before,
        "metrics/is_valid of a boolean result ran the analyzer again"
    );
    assert!(m.valid);
    let want = 8000.0 - 20.0 * PI;
    assert!(
        (m.volume - want).abs() <= 1e-7 * want,
        "volume: got {}, expected {want}",
        m.volume
    );

    // A moved copy: `translate` validated it, and metrics reuses that check.
    let before = analyzer_runs();
    let moved = K.translate(&cut, [100.0, 0.0, 0.0]).unwrap();
    assert!(
        analyzer_runs() > before,
        "the moved copy took the verdict of its source unchecked"
    );
    let before = analyzer_runs();
    assert!(K.metrics(&moved).unwrap().valid);
    assert_eq!(
        analyzer_runs(),
        before,
        "metrics of a moved result ran the analyzer again"
    );
}
