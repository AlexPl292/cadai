//! T163 acceptance check (language part): the 20 × 20 grid plate of
//! `pattern_single_boolean.rs` runs `BRepCheck_Analyzer` once on its result. Eval and metrics
//! ran it four times on that result before T163, ~0.21 s each of 2.07 s.
//!
//! The runs are counted, not timed: a time depends on the machine's load (T210). The counter
//! is global to the process, so this file holds one test: no other test of this binary runs
//! at the same time.
//!
//! Provenance of expected values: analytic, as in `pattern_single_boolean.rs`:
//! 220 × 220 × 5 with 400 holes r 2: V = 242000 − 400 · 20π; faces 6 planes + 400 cylinders.
//! Analyzer runs: the program with the cut and the same program without it differ by one
//! result, so by one run (the T163 criterion).

use std::f64::consts::PI;

use cad_kernel::{analyzer_runs, Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const TOOL: &str = "plate = box(220, 220, 5)\n\
                    hole = cylinder(2, 20, center=true).move(10, 10, 0)\n\
                    tool = hole.pattern_linear(X, 20, 10).pattern_linear(Y, 20, 10)\n";

/// Metrics of the result of `src`, and the analyzer runs of eval and metrics.
fn counted_metrics(src: &str) -> (Metrics, u64) {
    let before = analyzer_runs();
    let model = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success, got: {e}"),
    };
    let m = OcctKernel.metrics(model.result()).unwrap();
    (m, analyzer_runs() - before)
}

#[test]
fn the_grid_plate_is_checked_once() {
    let (tool, tool_runs) = counted_metrics(&format!("{TOOL}result = tool\n"));
    assert_eq!(tool.solids, 400);
    let (m, runs) = counted_metrics(&format!("{TOOL}result = plate - tool\n"));
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert_eq!(m.faces, 406);
    assert_eq!(m.face_types.cylinder, 400);
    let want = 242000.0 - 400.0 * 20.0 * PI;
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume: got {}, expected {want}",
        m.volume
    );
    // Every result is checked: the plate, the hole, its move and the 38 moved copies.
    assert!(tool_runs >= 41, "the tool took {tool_runs} analyzer runs");
    assert_eq!(
        runs,
        tool_runs + 1,
        "analyzer runs with the cut; {tool_runs} without it"
    );
}
