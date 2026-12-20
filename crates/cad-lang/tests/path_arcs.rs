//! T178 acceptance checks: path arcs by radius and by tangency, `radius_arc(to, r, large)`
//! and `tangent_arc(to)`.
//!
//! Provenance of expected values: analytic. Every profile is extruded 1 high, so the
//! volume equals the profile area.
//! - Circular segment of radius R and central angle θ: R²/2·(θ − sin θ); chord c gives
//!   θ = 2·asin(c / 2R). Chord 20, R 15: seg = 112.5·(θ − sin θ) = 52.38532377607794.
//! - Rectangle 20 × 10 with its top side replaced by an arc that bulges out: 200 + seg; one
//!   that bulges in: 200 − seg; the large arc of the same circle bulges out by the rest of
//!   the disk: 200 + πR² − seg. Its centre is (10, 10 + √125), top y = 10 + √125 + 15.
//! - Chord = diameter 20: half disk, 50π, y from 0 to 10.
//! - A tangent arc after a line heading +x from (20, 0) to (20, 20): half circle of
//!   radius 10 about (20, 10); 400 + 50π, x max 30.
//! - Tangent chain: (20, 0) heading +x to (30, 10): quarter, centre (20, 10), R 10, ends
//!   heading +y; then to (50, 30): centre (50, 10), R 20, quarter. Polygon of the corners
//!   (0,0) (20,0) (30,10) (50,30) (50,40) (0,40): 1550 (shoelace). The first arc bulges out
//!   of it by 50(π/2 − 1), the second cuts in by 200(π/2 − 1): 1700 − 75π.
//! - `radius_arc([20, 10], 10)` from (10, 0): counterclockwise quarter about (10, 10),
//!   ends heading +y; `tangent_arc([10, 30])`: centre (−5, 10) (on the line y = 10 and
//!   equidistant from (20, 10) and (10, 30)), R 25, θ = the angle between (25, 0) and
//!   (15, 20) = atan2(4, 3). Polygon (0,0) (10,0) (20,10)
//!   (10,30) (0,30): 450; segments 50(π/2 − 1) and 312.5(θ − sin θ): 518.3195719652487.
//! - Pipe elbow: line (10, −15, 0) → (10, 0, 0), then a tangent arc to (0, 10, 0): quarter
//!   of radius 10 about the origin. Disk r 3 swept: 9π·(15 + 10·π/2) = 9π(15 + 5π)
//!   (Pappus).
//! - Spline with tangents=[[1, 0], [0, 1]] ending at (20, 10) heading +y, then a tangent
//!   arc to (0, 10): half circle about (10, 10) of radius 10, top y = 20.

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn metrics(src: &str) -> Metrics {
    let m = OcctKernel.metrics(ok(src).result()).unwrap();
    assert!(m.valid, "invalid result for {src:?}");
    assert_eq!(m.solids, 1, "{src:?}");
    m
}

/// Metrics of `polyline(items)` extruded 1 high.
fn prism(items: &str) -> Metrics {
    metrics(&format!("result = extrude(polyline({items}), 1)\n"))
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            assert!(!e.message.contains("unknown function"), "{e}");
            e
        }
    }
}

fn assert_close(got: f64, want: f64, tol: f64) {
    assert!(
        (got - want).abs() <= tol * want.abs().max(1.0),
        "got {got}, expected {want}"
    );
}

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = format!("{} {}", e.message, e.hint).to_lowercase();
    for w in words {
        assert!(text.contains(w), "error {text:?} does not mention {w:?}");
    }
}

fn seg15() -> f64 {
    let theta = 2.0 * (10.0f64 / 15.0).asin();
    112.5 * (theta - theta.sin())
}

// ---- radius_arc ---------------------------------------------------------------------------

#[test]
fn radius_arc_counterclockwise_bulges_out() {
    let m = prism("[[0, 0], [20, 0], [20, 10], radius_arc([0, 10], 15), [0, 0]]");
    assert_close(200.0 + seg15(), 252.38532377607794, 1e-12);
    assert_close(m.volume, 252.38532377607794, 1e-9);
    assert_close(m.bbox.max[1], 10.0 + 15.0 - 125f64.sqrt(), 1e-9);
}

#[test]
fn radius_arc_negative_radius_is_clockwise() {
    let m = prism("[[0, 0], [20, 0], [20, 10], radius_arc([0, 10], -15), [0, 0]]");
    assert_close(m.volume, 147.61467622392206, 1e-9);
    assert_close(m.bbox.max[1], 10.0, 1e-9);
}

#[test]
fn radius_arc_large_takes_the_long_way() {
    let m = prism("[[0, 0], [20, 0], [20, 10], radius_arc([0, 10], 15, large=true), [0, 0]]");
    assert_close(200.0 + PI * 225.0 - seg15(), 854.4730232816255, 1e-12);
    assert_close(m.volume, 854.4730232816255, 1e-9);
    assert_close(m.bbox.max[1], 10.0 + 125f64.sqrt() + 15.0, 1e-9);
}

#[test]
fn radius_arc_on_a_diameter_is_a_half_circle() {
    let m = prism("[[0, 0], [20, 0], radius_arc([0, 0], 10)]");
    assert_close(m.volume, 50.0 * PI, 1e-9);
    assert_close(m.bbox.min[1], 0.0, 1e-9);
    assert_close(m.bbox.max[1], 10.0, 1e-9);
}

// ---- tangent_arc --------------------------------------------------------------------------

#[test]
fn tangent_arc_after_a_line() {
    let m = prism("[[0, 0], [20, 0], tangent_arc([20, 20]), [0, 20], [0, 0]]");
    assert_close(m.volume, 400.0 + 50.0 * PI, 1e-9);
    assert_close(m.bbox.max[0], 30.0, 1e-9);
}

#[test]
fn tangent_arc_chain() {
    let m = prism(
        "[[0, 0], [20, 0], tangent_arc([30, 10]), tangent_arc([50, 30]), [50, 40], [0, 40], \
         [0, 0]]",
    );
    assert_close(1700.0 - 75.0 * PI, 1464.3805509807655, 1e-12);
    assert_close(m.volume, 1464.3805509807655, 1e-9);
}

#[test]
fn tangent_arc_after_a_radius_arc() {
    let m = prism(
        "[[0, 0], [10, 0], radius_arc([20, 10], 10), tangent_arc([10, 30]), [0, 30], [0, 0]]",
    );
    let theta = 4f64.atan2(3.0);
    let want = 450.0 + 50.0 * (PI / 2.0 - 1.0) + 312.5 * (theta - theta.sin());
    assert_close(want, 518.3195719652487, 1e-12);
    assert_close(m.volume, 518.3195719652487, 1e-9);
}

#[test]
fn tangent_arc_after_a_three_point_arc() {
    // arc([20 + 10 sin 45, 10 − 10 cos 45], [30, 10]) is the same quarter as the first
    // arc of the chain above, so the result is the same.
    let m = prism(
        "[[0, 0], [20, 0], arc([20 + 10 * sin(45), 10 - 10 * cos(45)], [30, 10]), \
         tangent_arc([50, 30]), [50, 40], [0, 40], [0, 0]]",
    );
    assert_close(m.volume, 1464.3805509807655, 1e-9);
}

#[test]
fn tangent_arc_after_a_spline() {
    let m = prism(
        "[[0, 0], [10, 0], spline([[20, 10]], tangents=[[1, 0], [0, 1]]), \
         tangent_arc([0, 10]), [0, 0]]",
    );
    assert_close(m.bbox.max[1], 20.0, 1e-6);
}

#[test]
fn tangent_arc_in_a_sweep_path_makes_an_elbow() {
    let m = metrics(
        "result = sweep(circle(3, at=[10, 0], plane=XZ.offset(15)), \
         path3d([[10, -15, 0], [10, 0, 0], tangent_arc([0, 10, 0])]))\n",
    );
    assert_close(m.volume, 9.0 * PI * (15.0 + 5.0 * PI), 1e-6);
}

// ---- errors -------------------------------------------------------------------------------

#[test]
fn radius_smaller_than_half_the_chord_is_an_error() {
    let src = "result = extrude(polyline([[0, 0], [20, 0], radius_arc([0, 0], 5)]), 1)\n";
    let e = err(src);
    // At the item: `awk '{print index($0, "radius_arc")}'` gives 45.
    assert_eq!((e.line, e.col), (1, 45), "{e}");
    assert!(e.message.contains("20"), "names the chord: {e}");
    assert!(e.message.contains("10"), "names the smallest radius: {e}");
}

#[test]
fn zero_radius_is_an_error() {
    let src = "result = extrude(polyline([[0, 0], [20, 0], radius_arc([0, 0], 0)]), 1)\n";
    let e = err(src);
    // At the `r` argument: `awk '{print index($0, ", 0)]")}'` gives 62, the `0` is at 64.
    assert_eq!((e.line, e.col), (1, 64), "{e}");
    assert_mentions(&e, &["radius"]);
}

#[test]
fn arc_to_the_previous_point_is_an_error() {
    for (item, col) in [
        ("radius_arc([20, 0], 15)", 45),
        ("tangent_arc([20, 0])", 45),
    ] {
        let src = format!("result = extrude(polyline([[0, 0], [20, 0], {item}, [0, 0]]), 1)\n");
        let e = err(&src);
        assert_eq!((e.line, e.col), (1, col), "{e}");
        assert_mentions(&e, &["same"]);
    }
}

#[test]
fn arc_as_the_first_item_is_an_error() {
    for item in ["radius_arc([20, 0], 15)", "tangent_arc([20, 0])"] {
        let src = format!("result = extrude(polyline([{item}, [0, 0]]), 1)\n");
        let e = err(&src);
        // At the item: column of `[` after `polyline(` plus one = 28.
        assert_eq!((e.line, e.col), (1, 28), "{e}");
        assert_mentions(&e, &["starts with"]);
    }
    let e = err("result = path3d([tangent_arc([20, 0, 0]), [0, 0, 0]])\n");
    assert_eq!((e.line, e.col), (1, 18), "{e}");
}

#[test]
fn tangent_arc_with_no_segment_before_it_is_an_error() {
    let src = "result = extrude(polyline([[0, 0], tangent_arc([20, 20]), [0, 0]]), 1)\n";
    let e = err(src);
    // `awk '{print index($0, "tangent_arc")}'` gives 36.
    assert_eq!((e.line, e.col), (1, 36), "{e}");
    assert_mentions(&e, &["tangent"]);
}

#[test]
fn tangent_arc_on_the_start_tangent_line_is_an_error() {
    for to in ["[30, 0]", "[-10, 0]"] {
        let src = format!(
            "result = extrude(polyline([[0, 10], [0, 0], [20, 0], tangent_arc({to}), [0, 10]]), \
             1)\n"
        );
        let e = err(&src);
        // `awk '{print index($0, "tangent_arc")}'` gives 54.
        assert_eq!((e.line, e.col), (1, 54), "{e}");
        assert_mentions(&e, &["line"]);
    }
}

#[test]
fn three_d_points_in_a_polyline_are_an_error() {
    let src = "result = extrude(polyline([[0, 0], [20, 0], [20, 10], \
               tangent_arc([0, 10, 0]), [0, 0]]), 1)\n";
    let e = err(src);
    // `awk '{print index($0, "tangent_arc")}'` gives 55.
    assert_eq!((e.line, e.col), (1, 55), "{e}");
    assert_mentions(&e, &["path3d"]);

    let src = "result = extrude(polyline([[0, 0], [20, 0], [20, 10], \
               radius_arc([0, 10, 0], 15), [0, 0]]), 1)\n";
    let e = err(src);
    // At the `to` argument: `awk '{print index($0, "radius_arc")}'` 55, `[` at 66.
    assert_eq!((e.line, e.col), (1, 66), "{e}");
    assert_mentions(&e, &["2"]);
}

#[test]
fn two_d_tangent_arc_in_a_path3d_is_an_error() {
    let e = err("result = path3d([[0, 0, 0], [10, 0, 0], tangent_arc([20, 10])])\n");
    // `awk '{print index($0, "tangent_arc")}'` gives 41.
    assert_eq!((e.line, e.col), (1, 41), "{e}");
    assert_mentions(&e, &["[x, y, z]"]);
}

// ---- documentation ------------------------------------------------------------------------

#[test]
fn grammar_documents_both_items() {
    let ebnf = include_str!("../../../grammar/cad.ebnf");
    assert!(
        ebnf.contains("radius_arc(to, r, large=false)"),
        "radius_arc missing"
    );
    assert!(ebnf.contains("tangent_arc(to)"), "tangent_arc missing");
    let sweep = &ebnf[ebnf.find("path3d(points)").expect("path3d entry")..];
    let sweep = &sweep[..sweep.find("sweep(profile").expect("sweep entry")];
    assert!(
        sweep.contains("tangent_arc"),
        "path3d text lacks tangent_arc: {sweep}"
    );
}

// ---- review checks ------------------------------------------------------------------------

#[test]
fn repeated_point_before_a_3d_tangent_arc_names_the_real_cause() {
    let e = err(
        "result = sweep(circle(2), path3d([[0, 0, 0], [0, 0, 10], [0, 0, 10], \
                 tangent_arc([10, 0, 20])]))\n",
    );
    let text = format!("{} {}", e.message, e.hint).to_lowercase();
    assert!(
        !text.contains("lies on the line"),
        "blames the tangent line: {e}"
    );
    assert!(
        ["repeat", "same", "no direction"]
            .iter()
            .any(|w| text.contains(w)),
        "does not name the repeated point: {e}"
    );
}
