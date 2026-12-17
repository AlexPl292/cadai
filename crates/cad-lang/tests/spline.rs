//! T061 acceptance checks: `spline(points, tangents=)` items in `polyline` profiles.
//!
//! Provenance of expected values:
//! - analytic: a spline through collinear points is the straight segment, so a rectangle
//!   with one spline side keeps the area w·h. Pad / pocket add / remove area × depth.
//! - oracle (build123d, `oracle/` env, script in the T061 task Research): the face
//!   bounded by `Line((0, 0), (20, 0))`, `Spline((20, 0), (25, 8), (18, 16), (0, 12),
//!   tangents=...)` and `Line((0, 12), (0, 0))`, then `make_face()`, area by
//!   `BRepGProp.SurfaceProperties(face, props, 1e-9)` (converged: same value at eps 1e-6
//!   and 1e-12; equals Green's theorem ½∮(x dy − y dx) along the spline by Simpson's rule):
//!   - tangents ((1, 0), (-1, 0)): 316.2288773427338
//!   - no tangents: 388.18811870490316
//!   - `Spline((20, 0), (0, 12), tangents=((0, 1), (-1, 0)))`: 205.33333333333331
//!     (a cubic Hermite piece; = 616/3).

use cad_kernel::{GeomKind, Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

const AREA_TANGENTS: f64 = 316.228_877_342_733_8;
const AREA_FREE: f64 = 388.188_118_704_903_16;
const AREA_TWO_POINT: f64 = 205.333_333_333_333_31;

/// Spline outline with end tangents (oracle area `AREA_TANGENTS`).
const WITH_TANGENTS: &str = "polyline([[0, 0], [20, 0], spline([[25, 8], [18, 16], [0, 12]], \
                             tangents=[[1, 0], [-1, 0]]), [0, 0]])";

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

/// Area of the profile expression `expr`: the volume of its extrusion by 1.
fn area(expr: &str) -> f64 {
    let m = metrics(&format!("result = extrude({expr}, 1)\n"));
    assert_eq!(m.solids, 1, "{expr}");
    m.volume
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

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    assert!(
        words.iter().any(|w| text.contains(&w.to_lowercase())),
        "error {text:?} mentions none of {words:?}"
    );
}

// ---- geometry ----------------------------------------------------------------------------

#[test]
fn collinear_spline_is_a_straight_side() {
    // The right side of a 10 × 5 rectangle as a spline through collinear points.
    assert_close(
        area("polyline([[0, 0], [10, 0], spline([[10, 2], [10, 3.5], [10, 5]]), [0, 5], [0, 0]])"),
        50.0,
    );
    // A one-point spline is the straight segment to that point.
    assert_close(
        area("polyline([[0, 0], [10, 0], spline([[10, 5]]), [0, 5], [0, 0]])"),
        50.0,
    );
}

#[test]
fn spline_outline_matches_the_oracle() {
    assert_close(area(WITH_TANGENTS), AREA_TANGENTS);
    assert_close(
        area("polyline([[0, 0], [20, 0], spline([[25, 8], [18, 16], [0, 12]]), [0, 0]])"),
        AREA_FREE,
    );
    assert_close(
        area("polyline([[0, 0], [20, 0], spline([[0, 12]], tangents=[[0, 1], [-1, 0]]), [0, 0]])"),
        AREA_TWO_POINT,
    );
}

#[test]
fn only_the_tangent_direction_counts() {
    // build123d normalizes the tangents (scale=True): longer vectors give the same curve.
    assert_close(
        area(
            "polyline([[0, 0], [20, 0], spline([[25, 8], [18, 16], [0, 12]], \
             tangents=[[7, 0], [-0.5, 0]]), [0, 0]])",
        ),
        AREA_TANGENTS,
    );
}

#[test]
fn spline_end_tangents_follow_the_given_directions() {
    let m = ok(&format!("result = extrude({WITH_TANGENTS}, 1)\n"));
    let shape = m.result();
    let edges = OcctKernel.edges(shape).unwrap();
    let bottom = edges
        .iter()
        .position(|e| e.kind == GeomKind::Spline && e.center[2].abs() < 1e-6)
        .expect("a spline edge at z = 0");
    let ends = OcctKernel.edge_ends(shape, bottom).unwrap();
    let at =
        |e: &cad_kernel::EdgeEnd, p: [f64; 3]| (0..3).all(|k| (e.point[k] - p[k]).abs() < 1e-6);
    // `want` is the tangent in the drawing direction, from (20, 0) to (0, 12). The edge
    // tangents follow the curve parameter; flip `want` if the curve runs the other way.
    let sign = if at(&ends[0], [20.0, 0.0, 0.0]) {
        1.0
    } else {
        -1.0
    };
    let check = |point: [f64; 3], want: [f64; 3]| {
        let end = ends
            .iter()
            .find(|e| at(e, point))
            .unwrap_or_else(|| panic!("no edge end at {point:?}: {ends:?}"));
        for k in 0..3 {
            assert!(
                (end.tangent[k] - sign * want[k]).abs() < 1e-6,
                "tangent at {point:?} is {:?}, expected {:?}",
                end.tangent,
                want.map(|w| sign * w)
            );
        }
    };
    check([20.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    check([0.0, 12.0, 0.0], [-1.0, 0.0, 0.0]);
}

#[test]
fn spline_profiles_pad_and_pocket() {
    // Pad on the top face of a 40 × 30 × 5 box that covers the outline.
    let m = metrics(&format!(
        "b = box(40, 30, 5).move(-5, -5, 0)\nresult = b.pad({}, 3)\n",
        WITH_TANGENTS.replace("[0, 0]])", "[0, 0]], plane=XY.offset(5))")
    ));
    assert_close(m.volume, 40.0 * 30.0 * 5.0 + 3.0 * AREA_TANGENTS);
    // Blind pocket 4 deep from the top of a 40 × 30 × 10 box.
    let m = metrics(&format!(
        "b = box(40, 30, 10).move(-5, -5, 0)\nresult = b.pocket({}, 4)\n",
        WITH_TANGENTS.replace("[0, 0]])", "[0, 0]], plane=XY.offset(10))")
    ));
    assert_close(m.volume, 40.0 * 30.0 * 10.0 - 4.0 * AREA_TANGENTS);
}

#[test]
fn spline_edges_select_as_spline() {
    let src = format!("p = extrude({WITH_TANGENTS}, 2)\n");
    for selector in [
        "sel = p.edges(type=\"spline\")",
        "sel = p.edges(\"%SPLINE\")",
    ] {
        let m = ok(&format!("{src}{selector}\n"));
        let sel = m.selection("sel").expect("selection `sel`");
        assert_eq!(sel.items.len(), 2, "{selector}");
    }
}

// ---- errors ------------------------------------------------------------------------------

#[test]
fn spline_needs_a_point() {
    let e = err("p = polyline([[0, 0], [10, 0], spline([]), [0, 0]])\n");
    assert_eq!((e.line, e.col), (1, 32), "{e}");
    assert_mentions(&e, &["at least one point", "no point"]);
}

#[test]
fn spline_point_equal_to_the_previous_point() {
    // The first spline point repeats the polyline point before it.
    let e = err("p = polyline([[0, 0], [10, 0], spline([[10, 0], [5, 8]]), [0, 0]])\n");
    assert_eq!((e.line, e.col), (1, 40), "{e}");
    assert_mentions(&e, &["same as the previous", "repeat", "previous point"]);
    // Two equal points inside the spline.
    let e = err("p = polyline([[0, 0], [10, 0], spline([[15, 4], [15, 4], [5, 8]]), [0, 0]])\n");
    assert_eq!((e.line, e.col), (1, 49), "{e}");
    assert_mentions(&e, &["same as the previous", "repeat", "previous point"]);
}

#[test]
fn spline_outline_that_crosses_itself() {
    let e = err("p = polyline([[0, 0], [20, 0], spline([[25, 10], [10, -5], [0, 10]]), [0, 0]])\n");
    assert_eq!((e.line, e.col), (1, 5), "{e}");
    assert_mentions(&e, &["crosses itself", "self-intersect"]);
}

#[test]
fn bad_tangents_are_errors() {
    // One tangent instead of two: at the named argument.
    let e = err("p = polyline([[0, 0], [10, 0], spline([[5, 8], [0, 0]], tangents=[[1, 0]])])\n");
    assert_eq!((e.line, e.col), (1, 57), "{e}");
    assert_mentions(&e, &["two", "2 "]);
    // A zero tangent has no direction: at the item.
    let e = err(
        "p = polyline([[0, 0], [10, 0], spline([[5, 8], [0, 0]], tangents=[[1, 0], [0, 0]])])\n",
    );
    assert_eq!((e.line, e.col), (1, 75), "{e}");
    assert_mentions(&e, &["zero", "no direction"]);
}

#[test]
fn spline_belongs_in_a_polyline_after_a_point() {
    // `polygon` has straight sides only.
    let e = err("p = polygon([[0, 0], [10, 0], spline([[5, 8], [0, 0]])])\n");
    assert_eq!((e.line, e.col), (1, 31), "{e}");
    assert_mentions(&e, &["polyline"]);
    // A path cannot start with a spline.
    let e = err("p = polyline([spline([[10, 0], [5, 8]]), [0, 0]])\n");
    assert_eq!((e.line, e.col), (1, 15), "{e}");
    assert_mentions(&e, &["starts with", "start the path"]);
}
