//! T144 acceptance checks (language part): a pattern fuses its copies in one boolean.
//!
//! Provenance of expected values: analytic.
//! - Hole: cylinder r 2 through a plate 5 thick, so each hole removes π · 2² · 5 = 20π.
//! - Grid plate: 220 × 220 × 5 with 20 × 20 holes at 10 + 10·i: V = 242000 − 400 · 20π;
//!   faces 6 planes + 400 cylinders.
//! - Row plate: 4010 × 20 × 5 with 400 holes at x = 10 + 10·i: V = 401000 − 400 · 20π.
//! - Overlapping copies stay covered by `patterns.rs` (`overlapping_linear_copies_fuse`).
//!
//! Wall-time limits, measured before T144 (copy by copy) / with a prototype of one boolean,
//! in this test (debug build, one thread) and with the release CLI:
//! - grid tool alone (the nested pattern of 400 holes): test 4.74 s / 0.54 s, CLI 2.1 s /
//!   0.4 s. Limit 0.95 s = 4.74 / 5.
//! - row plate: test fails on the 60 s kernel window / passes, CLI 35.7 s / 2.2 s. Limit
//!   7 s: 5× faster than the CLI before.
//! - grid plate: test 7.24 s / 2.96 s, CLI 3.6 s / 2.3 s. The plate cut is one boolean in
//!   both; with 400 holes in one face it and the validity checks of its result take ~2 s,
//!   so 5× is out of reach for the whole part (task Research). Limit 5 s.

use std::f64::consts::PI;
use std::time::Instant;

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const GRID_TOOL_LIMIT: f64 = 0.95;
const GRID_PLATE_LIMIT: f64 = 5.0;

const HOLE: &str = "hole = cylinder(2, 20, center=true).move(10, 10, 0)\n";

fn timed_metrics(src: &str) -> (Metrics, f64) {
    let start = Instant::now();
    let m = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    let secs = start.elapsed().as_secs_f64();
    (OcctKernel.metrics(m.result()).unwrap(), secs)
}

fn assert_close(what: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "{what}: got {got}, expected {want}"
    );
}

#[test]
fn grid_tool_of_400_holes_is_fast() {
    let src = format!("{HOLE}result = hole.pattern_linear(X, 20, 10).pattern_linear(Y, 20, 10)\n");
    let (m, secs) = timed_metrics(&src);
    assert_eq!(m.solids, 400);
    assert_close("volume", m.volume, 400.0 * PI * 4.0 * 20.0);
    assert!(
        secs < GRID_TOOL_LIMIT,
        "the 20 × 20 hole pattern took {secs:.2} s"
    );
}

#[test]
fn plate_with_a_20_by_20_hole_grid() {
    let src = format!(
        "plate = box(220, 220, 5)\n{HOLE}\
         result = plate - hole.pattern_linear(X, 20, 10).pattern_linear(Y, 20, 10)\n"
    );
    let (m, secs) = timed_metrics(&src);
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert_eq!(m.faces, 406);
    assert_eq!(m.face_types.cylinder, 400);
    assert_close("volume", m.volume, 242000.0 - 400.0 * 20.0 * PI);
    assert!(secs < GRID_PLATE_LIMIT, "the grid plate took {secs:.2} s");
}

#[test]
fn plate_with_a_row_of_400_holes() {
    let src = format!(
        "plate = box(4010, 20, 5)\n{HOLE}result = plate - hole.pattern_linear(X, 400, 10)\n"
    );
    let (m, secs) = timed_metrics(&src);
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert_close("volume", m.volume, 401000.0 - 400.0 * 20.0 * PI);
    assert!(secs < 7.0, "the row plate took {secs:.2} s");
}
