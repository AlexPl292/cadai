//! T277 acceptance checks: a union whose profile arc is coaxial with a boss only to ~1e-6
//! (tangent points pasted with 6 decimals) gets a warning at `cad eval` that names the two
//! circles, their axis offset, that STEP export fails, and the fix; the STEP round-trip error
//! names the same cause. Exactly coaxial circles and clearly separate ones get no warning.
//!
//! Reproducer (ModelMania 2013 P1, bench run 2026-12-26-0827): the R10 arc from
//! (2.065017, -9.784462) to (2.380952, 9.712418) has its centre at (-1.3843e-6, 1.2484e-7)
//! (circle through the two points with radius 10), 1.390e-6 from the boss axis (0, 0):
//! hypot(1.3843e-6, 1.2484e-7) = 1.3899e-6.
//!
//! Provenance of expected values: `python3 tests/oracle/near_coaxial_union.py` (analytic):
//! the exact tangent points (R80 arc centre at 80 + r from both boss centres) and the volumes
//! V1 = 12 · A + 8 · π · 10² and V3 = 12 · A + 8 · π · (10² + 20² + 10²), with the outline
//! area A by Green's theorem over its arcs.

use cad_kernel::step_check::step_roundtrip;
use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

const K: OcctKernel = OcctKernel;

const REPRO: &str = "outline = polyline([[2.380952, 9.712418], \
    radius_arc([60.285714, 17.482353], 80), radius_arc([89.905470, 1.942232], -20), \
    radius_arc([100.614150, -30.920982], 80), radius_arc([83.842795, -41.784462], -10), \
    radius_arc([2.065017, -9.784462], 80), radius_arc([2.380952, 9.712418], -10, large=true)])\n\
    result = extrude(outline, 12) + cylinder(10, 20)\n";

/// Column of `+` in line 2 of `REPRO`: `awk '{print index($0, "+")}'` on
/// `result = extrude(outline, 12) + cylinder(10, 20)` prints 31.
const PLUS_COL: usize = 31;

/// The reproducer's outline with the exact tangent points (15 decimals, oracle script).
const EXACT: &str = "outline = polyline([[2.380952380952381, 9.712418121129113], \
    radius_arc([60.285714285714285, 17.482352618032404], 80), \
    radius_arc([89.905470005501911, 1.942231670028952], -20), \
    radius_arc([100.614150003056622, -30.920982405539473], 80), \
    radius_arc([83.842794910596339, -41.784462388969864], -10), \
    radius_arc([2.065017132818556, -9.784462388969862], 80), \
    radius_arc([2.380952380952381, 9.712418121129113], -10, large=true)])\n\
    result = extrude(outline, 12) + cylinder(10, 20)\n";

const HULL: &str = "plate = extrude(hull([circle(10), circle(20, at=[70, 0]), \
    circle(10, at=[92, -36])], radius=80), 12)\n\
    result = plate + (cylinder(10, 20) + cylinder(20, 20).move(70, 0, 0) \
    + cylinder(10, 20).move(92, -36, 0))\n";

const APART: &str = "result = extrude(circle(10), 12) + cylinder(10, 20).move(0.01, 0, 0)\n";

/// Analytic, oracle script: 12 · A + 8 · π · 10².
const V1: f64 = 40413.54179809461;
/// Analytic, oracle script: 12 · A + 8 · π · 600.
const V3: f64 = 52979.91241245378;

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&K, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

/// The warnings of `m` about nearly coaxial circles.
fn coaxial_warnings(m: &Model<OcctShape>) -> Vec<&LangError> {
    m.warnings
        .iter()
        .filter(|w| w.message.contains("coaxial"))
        .collect()
}

fn step_check(name: &str, shape: &OcctShape) -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("cadai-t277-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let step = dir.join("part.step");
    K.export_step(shape, &step).unwrap();
    let r = step_roundtrip(&K, shape, &step).map_err(|e| e.to_string());
    std::fs::remove_dir_all(&dir).unwrap();
    r
}

fn volume(m: &Model<OcctShape>) -> f64 {
    let metrics = K.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    metrics.volume
}

#[test]
fn the_reproducer_warns_at_the_plus_with_circles_offset_step_and_fix() {
    let m = ok(REPRO);
    let found = coaxial_warnings(&m);
    assert_eq!(found.len(), 1, "warnings: {:?}", m.warnings);
    let w = found[0];
    assert_eq!((w.line, w.col), (2, PLUS_COL), "position: {w}");
    let text = format!("{} {}", w.message, w.hint);
    for needle in [
        "radius 10",
        "1.39e-6",
        "STEP",
        "hull(",
        "radius=",
        "sqrt",
        "atan2",
    ] {
        assert!(text.contains(needle), "missing {needle:?} in: {w}");
    }
}

#[test]
fn the_reproducer_step_error_names_the_cause() {
    let m = ok(REPRO);
    let e = step_check("repro", m.result()).expect_err("the reproducer's STEP re-read fails");
    for needle in ["coaxial", "radius 10", "1.39e-6", "hull(", "radius="] {
        assert!(e.contains(needle), "missing {needle:?} in: {e}");
    }
}

#[test]
fn exact_tangent_points_give_no_warning_and_the_same_result() {
    let m = ok(EXACT);
    assert!(m.warnings.is_empty(), "warnings: {:?}", m.warnings);
    let got = volume(&m);
    assert!((got - V1).abs() <= 1e-6 * V1, "volume {got}, expected {V1}");
    step_check("exact", m.result()).unwrap();
}

#[test]
fn hull_with_three_bosses_gives_no_warning_and_the_same_result() {
    let m = ok(HULL);
    assert!(m.warnings.is_empty(), "warnings: {:?}", m.warnings);
    let got = volume(&m);
    assert!((got - V3).abs() <= 1e-6 * V3, "volume {got}, expected {V3}");
    step_check("hull", m.result()).unwrap();
}

#[test]
fn the_step_error_gives_the_cause_before_the_generic_text() {
    let m = ok(REPRO);
    let e = step_check("order", m.result()).expect_err("the reproducer's STEP re-read fails");
    // A sentence end doubled ("range.. Hint"); the fix text's list ellipsis `...]` is no
    // sentence end.
    assert!(!e.contains(".. "), "double period in: {e}");
    let cause = e.find("coaxial").expect("names the cause");
    if let Some(generic) = e.find("Sizes that are too small") {
        assert!(cause < generic, "the generic advice comes first: {e}");
    }
}

/// The same near-coaxial union in two statements, the second 100 higher (a move along z keeps
/// x and y exact): each union's STEP export fails, so each gets its warning.
#[test]
fn the_same_pair_in_another_statement_warns_again() {
    let second =
        "other = extrude(outline, 12).move(0, 0, 100) + cylinder(10, 20).move(0, 0, 100)\n";
    let m = ok(&format!("{REPRO}{second}"));
    let other = &m.parts.iter().find(|(n, _)| n == "other").unwrap().1;
    step_check("other", other).expect_err("the second union's STEP re-read fails too");
    let found = coaxial_warnings(&m);
    assert_eq!(found.len(), 2, "warnings: {:?}", m.warnings);
    // Column of `+`: awk '{print index($0, "+")}' on line 3 prints 46.
    assert_eq!(
        (found[1].line, found[1].col),
        (3, 46),
        "position: {}",
        found[1]
    );
}

/// A later union whose operand already has the pair adds no second warning.
#[test]
fn a_later_union_of_the_part_does_not_warn_again() {
    let m = ok(&format!(
        "{REPRO}more = result + box(10, 10, 10).move(40, -10, 0)\n"
    ));
    let found = coaxial_warnings(&m);
    assert_eq!(found.len(), 1, "warnings: {:?}", m.warnings);
}

#[test]
fn clearly_separate_circles_give_no_warning() {
    let m = ok(APART);
    assert!(m.warnings.is_empty(), "warnings: {:?}", m.warnings);
}
