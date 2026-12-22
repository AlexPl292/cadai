//! T193 acceptance checks: `polyline` closes itself with a straight side from its last point
//! to its first point, the same as `polygon`.

use std::f64::consts::PI;

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

fn volume(src: &str) -> f64 {
    let model = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{src}: {e}"));
    OcctKernel.metrics(model.result()).expect("metrics").volume
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

fn assert_rel(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs(),
        "got {got}, expected {want}"
    );
}

#[test]
fn open_straight_polyline_closes_with_a_straight_side() {
    // Triangle [0, 0], [10, 0], [10, 5]: area 10·5/2 = 25, × 3 = 75.
    let v = volume("result = extrude(polyline([[0, 0], [10, 0], [10, 5]]), 3)\n");
    assert_rel(v, 75.0);
}

#[test]
fn polyline_ending_with_an_arc_closes_with_a_straight_side() {
    // Half disc r = 10 (arc [10, 0] → [0, 10] → [-10, 0], closing side on the x axis):
    // area 50π, × 2 = 100π.
    let v = volume("result = extrude(polyline([[10, 0], arc([0, 10], [-10, 0])]), 2)\n");
    assert_rel(v, 100.0 * PI);
}

#[test]
fn closed_polyline_is_unchanged() {
    // Rectangle 10 × 5 written closed: area 50, × 3 = 150.
    let v = volume("result = extrude(polyline([[0, 0], [10, 0], [10, 5], [0, 5], [0, 0]]), 3)\n");
    assert_rel(v, 150.0);
}

#[test]
fn two_point_polyline_is_an_error_at_the_name() {
    let e = err("a = 1\np = polyline([[0, 0], [10, 0]])\nresult = extrude(p, 3)\n");
    assert_eq!((e.line, e.col), (2, 5), "{e}");
    let text = e.to_string().to_lowercase();
    assert!(
        ["at least 3 points", "zero area", "on one line"]
            .iter()
            .any(|w| text.contains(w)),
        "{text}"
    );
}

#[test]
fn closing_side_that_crosses_a_side_is_a_crossing_error() {
    // The closing side [20, 5] → [0, 0] crosses the side [10, 0] → [10, 10] at [10, 2.5].
    let e = err("p = polyline([[0, 0], [10, 0], [10, 10], [20, 5]])\nresult = extrude(p, 3)\n");
    assert_eq!((e.line, e.col), (1, 5), "{e}");
    assert!(e.to_string().contains("crosses itself"), "{e}");
}

#[test]
fn hints_say_polyline_closes_itself() {
    let e = err("p = polyline([[0, 0], [10, 0], [0, 5], [10, 5]])\nresult = extrude(p, 3)\n");
    assert!(!e.hint.contains("end at its first point"), "{}", e.hint);
    assert!(e.hint.contains("`polyline`"), "{}", e.hint);
    assert!(e.hint.contains("straight side"), "{}", e.hint);
    let e = err(
        "p = polygon([[0, 0], [10, 0], arc([12, 2], [10, 4]), [0, 4]])\nresult = extrude(p, 3)\n",
    );
    assert!(!e.hint.contains("end at its first point"), "{}", e.hint);
}

#[test]
fn spec_says_polyline_closes_itself() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    assert!(!spec.contains("end at its first point"), "grammar/cad.ebnf");
    let entry: String = spec
        .lines()
        .skip_while(|l| !l.trim_start().starts_with("polyline(points"))
        .take(2)
        .collect();
    assert!(entry.contains("straight side"), "{entry}");
}
