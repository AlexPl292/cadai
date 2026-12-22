//! T207 acceptance checks: a fillet that fails at the exact radius R is tried once more at
//! R · (1 − 1e-4); a result from that radius carries a note that names both radii.
//!
//! Reproducers (reduced from cadai ModelMania sources, see the T207 Research section):
//! - `HUB_WINDOW` (2008 P1): an R4 round at the root of a hub of radius 10 meets the plate top
//!   at radius 14 from the hub axis. The top edge of a hole of radius 5 at 21 from the axis
//!   gets R2: its round reaches 21 − 5 − 2 = 14 from the axis, exactly the end of the hub
//!   round (2008: window arc of radius r with its centre at 21.5 + 2 + r from the hub axis).
//! - `STEP` (2003 P1): a step down of height 3 under a plate; its concave edge gets R3, so
//!   the round reaches exactly the bottom edge of the step wall.
//! - `RIB` (2024 P1): a rib 4 wide, both top edges R2: a full round, not a nudge.
//!
//! Provenance of expected values (analytic; spandrel of a round with radius ρ: area
//! ρ²(1 − π/4), centroid c·ρ from the corner on each axis, c = (10 − 3π)/(12 − 3π);
//! Pappus for a revolved spandrel):
//! - `HUB_WINDOW` at R = 2: 80·60·10 + π·10²·10 + 4²(1 − π/4)·2π(10 + 4c) − π·5²·10
//!   − 2²(1 − π/4)·2π(5 + 2c) = 50561.83451622578. The hole round touches the hub round at
//!   one point only, so the two volumes add. Nudged to R = 1.9998 the formula gives
//!   50561.840632261585: the radius difference is bounded by 0.0062 mm³.
//! - `STEP` at R = 3: 50·50·13 + 50·50·10 + 50·3²(1 − π/4) = 57596.57082647115. Nudged to
//!   2.9997: 57596.55151327156, a bound of 0.0194 mm³.
//!
//! Tolerance: the radius bound plus 1e-6 relative for the kernel's volume integration.

use std::f64::consts::PI;

use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, fillet_nudges, LangError, Model, Session};

const HUB_WINDOW: &str =
    "base = box(80, 60, 10).move(-30, -30, -10) + cylinder(10, 20).move(0, 0, -10)\n\
    rounded = base.edges(radius=10, min_z=-1, max_z=1).fillet(4)\n\
    part = rounded - cylinder(5, 30).move(21, 0, -20)\n\
    result = part.edges(radius=5, min_z=-1).fillet(2)\n";

const STEP: &str = "part = box(50, 50, 13) + box(50, 50, 10).move(50, 0, 3)\n\
    result = part.edges(concave=true).fillet(3)\n";

const RIB: &str = "part = box(60, 30, 5).move(0, -15, -5) + box(50, 4, 10).move(5, -2, 0)\n\
    result = part.edges(min_z=9.9).fillet(2)\n";

/// A single edge whose round runs off a face 4 wide: R10 fails and so does R9.999.
const NARROW: &str = "b = box(30, 20, 10) - box(10, 20, 4).move(10, 0, 6)\n\
    result = b.edges(\"|Y\", max_x=11, min_z=9).fillet(10)\n";

/// The error of `NARROW` on the base commit (8df9e7e, `cad eval` with
/// `CADAI_LIFT_TIME_LIMITS=1`): the retry must not change it.
const NARROW_BASE_ERROR: &str = "line 2, col 43: `fillet` in `result` failed on 1 edge: it \
    fails with radius 10 because the face beside it is narrower than the radius 10 across the \
    edge. The round must touch that face 10 away from the edge and runs off its far edge. It \
    works with radius 3.6. The largest radius that works here: R≈3.9. Narrow faces: plane face \
    4 wide at (10, 5, 8). Failing edges: 1 edge [line (length 20) at (10, 10, 10) tags b]. \
    Hint: Use a radius below 4, e.g. 3.6. For the full radius (a round that runs over the far \
    edge, like a SOLIDWORKS fillet that overflows), make `b` (the statement that made that \
    face) reach more than 10 past the edge (a taller boss, a thicker plate), `fillet` there, \
    then cut the part back to the old face (`part - box(...)` beyond it).";

fn spandrel(r: f64) -> f64 {
    r * r * (1.0 - PI / 4.0)
}

fn centroid(r: f64) -> f64 {
    r * (10.0 - 3.0 * PI) / (12.0 - 3.0 * PI)
}

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// Volume of a valid one-solid result.
fn volume(m: &Model<OcctShape>) -> f64 {
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    metrics.volume
}

/// Runs `f` and returns its value and the number of nudged fillet trials it made.
fn counted<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let before = fillet_nudges();
    let out = f();
    (out, fillet_nudges() - before)
}

#[test]
fn hub_window_rounds_and_matches_the_analytic_volume() {
    let m = ok(HUB_WINDOW);
    let want =
        80.0 * 60.0 * 10.0 + PI * 100.0 * 10.0 + spandrel(4.0) * 2.0 * PI * (10.0 + centroid(4.0))
            - PI * 25.0 * 10.0
            - spandrel(2.0) * 2.0 * PI * (5.0 + centroid(2.0));
    assert!((want - 50561.83451622578).abs() < 1e-6, "formula {want}");
    let tol = 0.0062 + 1e-6 * want;
    let got = volume(&m);
    assert!(
        (got - want).abs() <= tol,
        "volume {got}, expected {want} ± {tol}"
    );
}

#[test]
fn step_end_wall_rounds_and_matches_the_analytic_volume() {
    let m = ok(STEP);
    let want = 50.0 * 50.0 * 13.0 + 50.0 * 50.0 * 10.0 + 50.0 * spandrel(3.0);
    assert!((want - 57596.57082647115).abs() < 1e-6, "formula {want}");
    let tol = 0.0194 + 1e-6 * want;
    let got = volume(&m);
    assert!(
        (got - want).abs() <= tol,
        "volume {got}, expected {want} ± {tol}"
    );
}

#[test]
fn the_note_names_the_statement_and_both_radii() {
    let m = ok(HUB_WINDOW);
    let notes: Vec<&String> = m
        .notes
        .iter()
        .filter(|n| n.contains("rounded as"))
        .collect();
    assert_eq!(notes.len(), 1, "notes: {:?}", m.notes);
    let note = notes[0];
    assert!(note.contains("R2 rounded as R1.9998"), "note: {note}");
    assert!(note.contains("`result`"), "note: {note}");
    assert!(note.starts_with("line 4:"), "note: {note}");
    assert!(!note.contains('\n'), "note is not one line: {note}");

    let m = ok(STEP);
    assert!(
        m.notes.iter().any(|n| n.contains("R3 rounded as R2.9997")),
        "notes: {:?}",
        m.notes
    );
}

#[test]
fn the_observation_shows_the_note() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let obs = s.eval(HUB_WINDOW).unwrap_or_else(|e| panic!("{e}"));
    let lines: Vec<&str> = obs.lines().filter(|l| l.contains("rounded as")).collect();
    assert_eq!(lines.len(), 1, "observation: {obs}");
    assert!(
        lines[0].contains("R2 rounded as R1.9998"),
        "observation: {obs}"
    );
    assert!(lines[0].contains("`result`"), "observation: {obs}");
}

#[test]
fn a_rib_two_radii_wide_keeps_the_full_round_error() {
    let (e, nudges) = counted(|| err(RIB));
    assert_eq!(nudges, 0, "the full-round case is not nudged");
    assert_eq!(e.line, 2, "{e}");
    let text = e.to_string();
    assert!(text.contains("twice the radius"), "{text}");
    assert!(text.contains("full_round"), "{text}");
    assert!(!text.contains("rounded as"), "{text}");
}

#[test]
fn a_fillet_that_fails_at_both_radii_keeps_the_base_error() {
    let (e, nudges) = counted(|| err(NARROW));
    assert_eq!(nudges, 1, "one retry");
    assert_eq!(e.to_string(), NARROW_BASE_ERROR);
}

#[test]
fn the_retry_runs_once_per_statement() {
    let (_, nudges) = counted(|| ok(HUB_WINDOW));
    assert_eq!(nudges, 1);
    let (_, nudges) = counted(|| ok(STEP));
    assert_eq!(nudges, 1);
}

#[test]
fn a_fillet_that_works_at_r_is_not_retried() {
    let src = "b = box(20, 20, 10)\nresult = b.edges(\"|Z\").fillet(2)\n";
    let (m, nudges) = counted(|| ok(src));
    assert_eq!(nudges, 0);
    assert!(
        m.notes.iter().all(|n| !n.contains("rounded as")),
        "{:?}",
        m.notes
    );
    // Four vertical edges of a 20 × 20 × 10 box with R2: 4000 − 4 · 10 · spandrel(2).
    let want = 4000.0 - 40.0 * spandrel(2.0);
    let got = volume(&m);
    assert!(
        (got - want).abs() <= 1e-6 * want,
        "volume {got}, expected {want}"
    );
}

/// Review check: the note names the radius as written, not rounded to 4 decimals.
#[test]
fn the_note_keeps_the_digits_of_the_requested_radius() {
    let m = ok(&HUB_WINDOW.replace("fillet(2)", "fillet(2.00004)"));
    let note = m
        .notes
        .iter()
        .find(|n| n.contains("rounded as"))
        .unwrap_or_else(|| panic!("notes: {:?}", m.notes));
    assert!(
        note.contains("R2.00004 rounded as R1.99984"),
        "note: {note}"
    );
}

#[test]
fn spec_states_the_retry() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    assert!(
        spec.contains("1e-4 smaller"),
        "grammar/cad.ebnf does not state the retry"
    );
}
