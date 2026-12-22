//! T144 acceptance checks (language part): a pattern fuses its copies in one boolean.
//!
//! Provenance of expected values: analytic.
//! - Hole: cylinder r 2 through a plate 5 thick, so each hole removes π · 2² · 5 = 20π.
//! - Grid plate: 220 × 220 × 5 with 20 × 20 holes at 10 + 10·i: V = 242000 − 400 · 20π;
//!   faces 6 planes + 400 cylinders.
//! - Row plate: 4010 × 20 × 5 with 400 holes at x = 10 + 10·i: V = 401000 − 400 · 20π.
//! - Overlapping copies stay covered by `patterns.rs` (`overlapping_linear_copies_fuse`).
//! - Boolean runs: one per `pattern_linear` and one per `-` (the T144 criterion). Copy by
//!   copy, a pattern of n takes n − 1 runs, each on the growing result: 38 for the grid tool
//!   (4.74 s in this test before T144), 399 for the row (35.7 s with the release CLI).
//!
//! The runs are counted, not timed: a time depends on the machine's load (T210).

use std::f64::consts::PI;

use cad_kernel::testing::boolean_runs;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const HOLE: &str = "hole = cylinder(2, 20, center=true).move(10, 10, 0)\n";

/// Metrics of the result of `src`, and the boolean runs of its eval.
fn counted_metrics(src: &str) -> (Metrics, u64) {
    let before = boolean_runs();
    let m = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    let runs = boolean_runs() - before;
    (OcctKernel.metrics(m.result()).unwrap(), runs)
}

fn assert_close(what: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "{what}: got {got}, expected {want}"
    );
}

#[test]
fn grid_tool_of_400_holes_takes_one_boolean_per_pattern() {
    let src = format!("{HOLE}result = hole.pattern_linear(X, 20, 10).pattern_linear(Y, 20, 10)\n");
    let (m, runs) = counted_metrics(&src);
    assert_eq!(m.solids, 400);
    assert_close("volume", m.volume, 400.0 * PI * 4.0 * 20.0);
    assert_eq!(runs, 2, "boolean runs of the 20 × 20 hole pattern");
}

#[test]
fn plate_with_a_20_by_20_hole_grid() {
    let src = format!(
        "plate = box(220, 220, 5)\n{HOLE}\
         result = plate - hole.pattern_linear(X, 20, 10).pattern_linear(Y, 20, 10)\n"
    );
    let (m, runs) = counted_metrics(&src);
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert_eq!(m.faces, 406);
    assert_eq!(m.face_types.cylinder, 400);
    assert_close("volume", m.volume, 242000.0 - 400.0 * 20.0 * PI);
    assert_eq!(runs, 3, "boolean runs of the grid plate");
}

#[test]
fn plate_with_a_row_of_400_holes() {
    let src = format!(
        "plate = box(4010, 20, 5)\n{HOLE}result = plate - hole.pattern_linear(X, 400, 10)\n"
    );
    let (m, runs) = counted_metrics(&src);
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert_close("volume", m.volume, 401000.0 - 400.0 * 20.0 * PI);
    assert_eq!(runs, 2, "boolean runs of the row plate");
}
