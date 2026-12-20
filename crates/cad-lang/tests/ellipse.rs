//! T179 acceptance checks: `ellipse(rx, ry, at, angle, plane)` profile.
//!
//! Provenance of expected values: analytic.
//! - Ellipse area A = π·rx·ry; a prism of height h has volume A·h.
//! - Axis-aligned ellipse bbox: 2·rx × 2·ry; turned 90° the two sizes swap; the bbox centre
//!   is the ellipse centre `at`.
//! - Ruled loft between two similar, coaxial ellipses (elliptic frustum): a cone section
//!   scaled linearly, V = h/3·(A1 + A2 + √(A1·A2)).
//!   A1 = π·20·10 = 200π, A2 = π·10·5 = 50π, √(A1·A2) = 100π; V = 30/3·350π = 3500π.
//! - Pocket of depth d into a box removes A·d: 60·40·10 − π·20·8·4.
//! - Edge kinds: a prism of an exact ellipse has one ellipse edge on the top and one on the
//!   bottom outline; the side seam is a line.

use std::f64::consts::PI;

use cad_core::select::Selection;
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
    m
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

fn assert_size(m: &Metrics, x: f64, y: f64, z: f64) {
    assert_close(m.bbox.max[0] - m.bbox.min[0], x);
    assert_close(m.bbox.max[1] - m.bbox.min[1], y);
    assert_close(m.bbox.max[2] - m.bbox.min[2], z);
}

fn assert_centre(m: &Metrics, x: f64, y: f64) {
    assert_close((m.bbox.max[0] + m.bbox.min[0]) / 2.0, x);
    assert_close((m.bbox.max[1] + m.bbox.min[1]) / 2.0, y);
}

fn sel(src: &str) -> Selection {
    ok(src)
        .selection("sel")
        .unwrap_or_else(|| panic!("no selection `sel` in {src:?}"))
        .clone()
}

#[test]
fn extruded_ellipse_volume_and_bbox() {
    let m = metrics("result = extrude(ellipse(20, 8), 10)\n");
    assert_eq!(m.solids, 1);
    assert_close(m.volume, PI * 20.0 * 8.0 * 10.0);
    assert_size(&m, 40.0, 16.0, 10.0);
    assert_centre(&m, 0.0, 0.0);
}

#[test]
fn angle_turns_the_x_semi_axis() {
    let m = metrics("result = extrude(ellipse(20, 8, angle=90), 10)\n");
    assert_close(m.volume, PI * 20.0 * 8.0 * 10.0);
    assert_size(&m, 16.0, 40.0, 10.0);
}

#[test]
fn at_moves_the_centre() {
    let m = metrics("result = extrude(ellipse(20, 8, at=[5, -3]), 10)\n");
    assert_centre(&m, 5.0, -3.0);
    assert_size(&m, 40.0, 16.0, 10.0);
}

#[test]
fn rx_smaller_than_ry_and_equal() {
    let m = metrics("result = extrude(ellipse(rx=8, ry=20), 10)\n");
    assert_close(m.volume, PI * 8.0 * 20.0 * 10.0);
    assert_size(&m, 16.0, 40.0, 10.0);
    let m = metrics("result = extrude(ellipse(5, 5), 2)\n");
    assert_close(m.volume, PI * 25.0 * 2.0);
    assert_size(&m, 10.0, 10.0, 2.0);
}

#[test]
fn outline_edges_are_exact_ellipses() {
    let s = sel("p = extrude(ellipse(20, 8), 10)\nsel = p.edges(type=\"ellipse\")\n");
    assert_eq!(s.items.len(), 2, "{s:?}");
    let s = sel("p = extrude(ellipse(8, 20, angle=30), 10)\nsel = p.edges(type=\"ellipse\")\n");
    assert_eq!(s.items.len(), 2, "{s:?}");
    let p = ok("result = extrude(ellipse(20, 8), 10)\n");
    let edges = OcctKernel.edges(p.result()).unwrap();
    assert!(
        edges.iter().all(|e| e.kind != GeomKind::Spline),
        "spline edge in {edges:?}"
    );
}

#[test]
fn ruled_loft_is_an_elliptic_frustum() {
    let m = metrics(
        "result = loft([ellipse(20, 10), ellipse(10, 5, plane=XY.offset(30))], ruled=true)\n",
    );
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 30.0 / 3.0 * (200.0 + 50.0 + 100.0) * PI);
}

#[test]
fn pocket_and_profile_boolean() {
    let m = metrics(
        "result = pocket(box(60, 40, 10), ellipse(20, 8, at=[30, 20], plane=XY.offset(10)), 4)\n",
    );
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 24000.0 - PI * 20.0 * 8.0 * 4.0);
    // Ellipse minus a centred disk of radius 4 (inside the ellipse).
    let m = metrics("result = extrude(ellipse(20, 8) - circle(4), 1)\n");
    assert_close(m.volume, PI * 20.0 * 8.0 - PI * 16.0);
}

#[test]
fn non_positive_semi_axis_is_an_error() {
    let e = err("result = ellipse(0, 8)\n");
    assert_eq!((e.line, e.col), (1, 18), "{e}");
    let text = e.to_string();
    assert!(text.contains("ellipse") && text.contains("rx"), "{text}");
    let e = err("result = ellipse(20, -1)\n");
    assert_eq!((e.line, e.col), (1, 22), "{e}");
    let text = e.to_string();
    assert!(text.contains("ellipse") && text.contains("ry"), "{text}");
}

#[test]
fn grammar_lists_ellipse() {
    let ebnf = include_str!("../../../grammar/cad.ebnf");
    assert!(
        ebnf.contains("ellipse(rx, ry"),
        "grammar/cad.ebnf lacks ellipse"
    );
}
