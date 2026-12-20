//! T180 acceptance checks: `hull(items, radius=r)`, a hull whose sides are concave arcs of
//! radius r tangent to the two neighbour items.
//!
//! Provenance of expected values. Profiles are extruded 1 high (volume = area) unless named.
//! - Construction (analytic): a side from item A (centre a, radius r1) to item B (b, r2) is
//!   an arc of radius R about the point C outside the hull with |C − a| = R + r1 and
//!   |C − b| = R + r2 (circle-circle intersection). It touches A at a + r1·(C − a)/|C − a|.
//!   Area = area(polygon of the item centres, in hull order) + Σ sides [triangle(a, b, C)
//!   − R²·γ/2] (γ = angle a C b) + Σ items r²/2 · (sweep from the contact of the side
//!   before to that of the side after).
//! - Two equal circles r 10 at distance 60, R 80, closed form: centres (30, ±h),
//!   h = √(90² − 30²), φ = atan2(h, 30); area = 2·(r²/2)(2π − 2φ) + 2·(T − S),
//!   T = (60 + 60·(1 − 10/90))/2 · h·10/90, S = R²/2·(α − sin α), α = 2·asin(30/90), R = 80:
//!   1123.383030780185. The construction gives 1123.3830307801873; build123d (three-point
//!   arcs, `Face(Wire(...))`, extrude 1) 1123.3830307801854.
//! - Unequal circles r 10 at 0 and r 20 at (70, 0), R 80: centres (3000/140, ±√(90² − a²)),
//!   a = (70² + 90² − 100²)/(2·70) = 21.428571428571427; construction 2346.594216663887;
//!   build123d 2346.594216663889.
//! - Point (0, 0) and circle r 10 at (60, 0), R 200: construction with r1 = 0 (no sector at
//!   the point), centres (p, ±h), p = (60² + 200² − 210²)/120 = −25/6 < 0, so both arcs
//!   leave the point outward (a sharp corner): 598.0476069631147; build123d volume
//!   598.0476069631189, valid.
//! - The same with R 80 crosses itself: p = 1900/120 > 0, h = √(80² − p²) ≈ 78.42, so the
//!   arc about (p, h) through the point dips to y = h − 80 ≈ −1.58 below the centre line,
//!   and its mirror arc crosses it at (2p, 0). build123d builds that face but reports it
//!   invalid.
//! - Three bosses (ModelMania 2013 layout) r 10 at 0, r 20 at (70, 0), r 10 at (92, −36),
//!   R 80, extruded 12: build123d volume 37900.26767522274 (the same build123d construction
//!   with the three arc centres); the construction gives 12 · 3158.3556396018953.
//! - Tangent-line hull of the two equal circles: 60·20 + 100π.

use std::f64::consts::PI;

use cad_kernel::{GeomKind, Kernel, Metrics, OcctKernel, OcctShape};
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

/// Area of the profile expression `expr`: the volume of the profile extruded by 1.
fn area(expr: &str) -> f64 {
    metrics(&format!("result = extrude({expr}, 1)\n")).volume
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
        (got - want).abs() <= 1e-9 * want.abs().max(1.0),
        "got {got}, expected {want}"
    );
}

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = format!("{} {}", e.message, e.hint).to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "error {text:?} does not mention {w:?}"
        );
    }
}

/// Radii of the circle edges of the profile `expr` extruded `h` high, sorted; asserts that
/// every other edge is a vertical line of length `h` (no line on the outline).
fn outline_circle_radii(expr: &str, h: f64) -> Vec<f64> {
    let m = ok(&format!("result = extrude({expr}, {h})\n"));
    let edges = OcctKernel.edges(m.result()).unwrap();
    let mut radii = Vec::new();
    for e in &edges {
        match e.kind {
            GeomKind::Circle => radii.push(e.radius.unwrap()),
            GeomKind::Line => assert!((e.size - h).abs() < 1e-9, "outline line {e:?}"),
            _ => panic!("unexpected edge {e:?}"),
        }
    }
    radii.sort_by(f64::total_cmp);
    radii
}

const EQUAL: &str = "hull([circle(10), circle(10, at=[60, 0])], radius=80)";
const THREE: &str =
    "hull([circle(10), circle(20, at=[70, 0]), circle(10, at=[92, -36])], radius=80)";

#[test]
fn two_equal_circles() {
    assert_close(area(EQUAL), 1123.383030780185);
}

#[test]
fn two_equal_circles_outline_is_four_arcs() {
    let radii = outline_circle_radii(EQUAL, 1.0);
    // Each outline edge appears on the top and on the bottom face.
    let want = [10.0, 10.0, 10.0, 10.0, 80.0, 80.0, 80.0, 80.0];
    assert_eq!(radii.len(), want.len(), "{radii:?}");
    for (g, w) in radii.iter().zip(want) {
        assert!((g - w).abs() < 1e-9, "{radii:?}");
    }
}

#[test]
fn unequal_circles() {
    assert_close(
        area("hull([circle(10), circle(20, at=[70, 0])], radius=80)"),
        2346.594216663887,
    );
}

#[test]
fn three_bosses() {
    let m = metrics(&format!("result = extrude({THREE}, 12)\n"));
    assert_close(m.volume, 37900.26767522274);
    let radii = outline_circle_radii(THREE, 12.0);
    assert_eq!(radii.len(), 12, "6 outline arcs, top and bottom: {radii:?}");
    assert_eq!(radii.iter().filter(|r| (*r - 80.0).abs() < 1e-9).count(), 6);
}

#[test]
fn point_item() {
    assert_close(
        area("hull([[0, 0], circle(10, at=[60, 0])], radius=200)"),
        598.0476069631147,
    );
    // Too small a radius at a point: the arcs through it cross.
    let e = err("result = extrude(hull([[0, 0], circle(10, at=[60, 0])], radius=80), 1)\n");
    assert_mentions(&e, &["hull", "radius", "cross"]);
}

#[test]
fn large_radius_approaches_the_tangent_hull() {
    let lines = 60.0 * 20.0 + 100.0 * PI;
    let got = area("hull([circle(10), circle(10, at=[60, 0])], radius=1e5)");
    assert!(got < lines, "{got} not below {lines}");
    assert!((lines - got) / lines < 1e-3, "{got} vs {lines}");
}

#[test]
fn grammar_documents_the_radius() {
    let ebnf = include_str!("../../../grammar/cad.ebnf");
    let start = ebnf
        .find("     hull(items")
        .expect("hull entry in grammar/cad.ebnf");
    let entry: String = ebnf[start..]
        .lines()
        .enumerate()
        .take_while(|(k, l)| *k == 0 || l.starts_with("       "))
        .map(|(_, l)| format!("{l}\n"))
        .collect();
    assert!(entry.contains("radius="), "{entry}");
    assert!(
        entry.contains("radius=80)"),
        "no example with radius=80: {entry}"
    );
}

#[test]
fn radius_not_positive_is_an_error() {
    for r in ["0", "-5"] {
        let e = err(&format!(
            "result = hull([circle(10), circle(10, at=[60, 0])], radius={r})\n"
        ));
        // At the argument name `radius`.
        assert_eq!((e.line, e.col), (1, 53), "{e}");
        assert_mentions(&e, &["hull", "radius", "positive"]);
    }
}

#[test]
fn radius_too_small_to_reach_is_an_error() {
    // d = 60 > 2·15 + 10 + 10: the smallest radius is (60 − 20)/2 = 20.
    let e = err("result = hull([circle(10), circle(10, at=[60, 0])], radius=15)\n");
    assert_eq!((e.line, e.col), (1, 53), "{e}");
    assert_mentions(&e, &["hull", "radius", "item 1", "item 2", "20"]);
}

#[test]
fn arc_cutting_into_a_third_item_is_an_error() {
    // The arcs about (30, ±84.85) come down to y = ±4.85; the circle r 9 at (30, 0) reaches
    // y = ±9.
    let e = err(
        "result = hull([circle(10), circle(10, at=[60, 0]), circle(9, at=[30, 0])], radius=80)\n",
    );
    // At the third item.
    assert_eq!((e.line, e.col), (1, 52), "{e}");
    assert_mentions(&e, &["hull", "item 3", "radius"]);
}

/// Review check: a large radius still detects a shallow cut. R 1e6: the arc centre is at
/// height h = √(1000010² − 30²), the arc comes down to h − 1e6 = 10 − 30²/(2·1000010) + …
/// ≈ 10 − 4.5e-4 and cuts the circle r 10 at (30, 0) by about 4.5e-4.
#[test]
fn shallow_cut_at_a_large_radius_is_an_error() {
    let e = err(
        "result = hull([circle(10), circle(10, at=[60, 0]), circle(10, at=[30, 0])], radius=1e6)\n",
    );
    assert_mentions(&e, &["hull", "item 3", "radius"]);
}

#[test]
fn arcs_that_cross_are_an_error() {
    // R 30: the arcs about (30, ±√700 ≈ ±26.5) reach 3.5 past the centre line y = 0, so the
    // top and bottom arcs cross. No panic, no invalid solid.
    let e = err("result = extrude(hull([circle(10), circle(10, at=[60, 0])], radius=30), 1)\n");
    assert_mentions(&e, &["hull", "radius", "cross"]);
}

#[test]
fn radius_not_a_number_is_an_error() {
    let e = err("result = hull([circle(10), circle(10, at=[60, 0])], radius=XY)\n");
    assert_eq!((e.line, e.col), (1, 53), "{e}");
    assert_mentions(&e, &["hull", "radius", "number"]);
}
