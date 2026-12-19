//! T149 acceptance checks: `distance(a, b)` and the number form `expect(value, expected)`.
//!
//! Provenance of expected values: analytic.
//! - Two 10 mm cubes, the second moved +20 along X: gap 10. Point (20, 5, 5) to the first
//!   cube: 10.
//! - Box 10 × 20 × 30: faces x = 0 and x = 10 → 10; faces x = 10 and y = 20 share an edge → 0.
//! - Tops of two 10 mm cubes, the second moved by (20, 0, 5): parallel planes z = 10 and
//!   z = 15 → plane distance 5 (their minimum distance would be √(10² + 5²) = 11.18).
//! - Plate 100 × 40 × 10 with two r 4 through holes at x = 20 and x = 50 (pattern spacing 30),
//!   y = 20: axis distance 30 (the minimum distance of the hole walls would be 30 − 8 = 22);
//!   hole axis at x = 20 to the face x = 0 → 20; to the face y = 40 → 20.
//! - Box 40 × 30 × 20, top removed, shell 2 inward: wall x = 0 to x = 2 → 2; floor z = 0 to
//!   z = 2 → 2.
//! - Points (0, 0, 0) and (3, 4, 12) → 13. Point (13, 14, 5) to the face x = 10 (y, z in
//!   [0, 10]) of a 10 mm cube: nearest point (10, 10, 5), √(3² + 4²) = 5.
//! - Vertical cube edges at (0, 0) and (10, 10): parallel lines, not planes → √200 = 14.1421.
//! - Cylinder r 10 minus coaxial r 6: coaxial faces → the radial wall 4.
//! - Report: 30 vs 31 → diff −1, −3.23 %; 30 vs 30.02 at tol 0.001 → passes (0.067 %).
//! - Positions: a call at its name, a method call at its method name, a positional argument at
//!   its first token, a named argument at its name (parser convention); columns counted with
//!   `awk '{print index($0, "...")}'`.

use cad_kernel::{OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model, Session};

const CUBES: &str = "a = box(10, 10, 10)\nb = box(10, 10, 10).move(20, 0, 0)\n";
const CUBE: &str = "c = box(10, 10, 10)\n";
const PLATE: &str = "plate = box(100, 40, 10)\n\
    holes = cylinder(r=4, h=10).move(20, 20, 0).pattern_linear(X, 2, 30)\n\
    result = plate - holes\n";
const H1: &str = "result.face(type=\"cylinder\", max_x=30)";
const H2: &str = "result.face(type=\"cylinder\", min_x=30)";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn fails(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn observe(src: &str) -> String {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(src)
        .unwrap_or_else(|e| panic!("expected success for {src:?}, got: {e}"))
}

fn mentions(text: &str, words: &[&str]) {
    let lower = text.to_lowercase();
    for w in words {
        assert!(
            lower.contains(&w.to_lowercase()),
            "{text:?} does not mention {w:?}"
        );
    }
}

/// The measured value of the only check of `src` (an `expect(distance(...), 0)` line).
fn measured(prefix: &str, a: &str, b: &str) -> f64 {
    let m = ok(&format!("{prefix}expect(distance({a}, {b}), 0)\n"));
    assert_eq!(m.checks.len(), 1, "one check expected");
    m.checks[0].measured
}

fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-6, "got {got}, want {want}");
}

// ---- distance -----------------------------------------------------------------------------

#[test]
fn distance_between_two_shapes() {
    close(measured(CUBES, "a", "b"), 10.0);
}

#[test]
fn distance_between_box_faces() {
    let p = "c = box(10, 20, 30)\n";
    close(measured(p, "c.face(\">X\")", "c.face(\"<X\")"), 10.0);
    close(measured(p, "c.face(\">X\")", "c.face(\">Y\")"), 0.0);
}

#[test]
fn parallel_planar_faces_give_the_plane_distance() {
    let p = "a = box(10, 10, 10)\nb = box(10, 10, 10).move(20, 0, 5)\n";
    close(measured(p, "a.face(\">Z\")", "b.face(\">Z\")"), 5.0);
}

#[test]
fn hole_spacing_is_the_axis_distance() {
    close(measured(PLATE, H1, H2), 30.0);
    let e1 = "result.edge(\">Z\", type=\"circle\", max_x=30)";
    let e2 = "result.edge(\">Z\", type=\"circle\", min_x=30)";
    close(measured(PLATE, e1, e2), 30.0);
}

#[test]
fn hole_axis_to_a_side_face() {
    close(measured(PLATE, H1, "result.face(\"<X\")"), 20.0);
    close(measured(PLATE, "result.face(\">Y\")", H1), 20.0);
}

#[test]
fn wall_of_a_shell() {
    let p = "s = box(40, 30, 20).faces(\">Z\").shell(2)\n";
    close(
        measured(p, "s.face(\"<X\")", "s.face(\"+X\", max_x=10)"),
        2.0,
    );
    close(
        measured(p, "s.face(\"<Z\")", "s.face(\"+Z\", max_z=10)"),
        2.0,
    );
}

#[test]
fn points_as_vertices() {
    // A program must output a shape; CUBE gives it one.
    close(measured(CUBE, "[0, 0, 0]", "[3, 4, 12]"), 13.0);
    close(measured(CUBE, "[13, 14, 5]", "c.face(\">X\")"), 5.0);
    close(measured(CUBE, "c", "[20, 5, 5]"), 10.0);
}

#[test]
fn parallel_line_edges_give_the_minimum_distance() {
    close(
        measured(CUBE, "c.edge(\"<X\", \"<Y\")", "c.edge(\">X\", \">Y\")"),
        200f64.sqrt(),
    );
}

#[test]
fn coaxial_faces_give_the_wall() {
    let p = "tube = cylinder(r=10, h=20) - cylinder(r=6, h=20)\n";
    close(
        measured(
            p,
            "tube.face(type=\"cylinder\", radius=6)",
            "tube.face(type=\"cylinder\", radius=10)",
        ),
        4.0,
    );
}

#[test]
fn distance_is_a_number_and_has_a_method_form() {
    let m = ok(&format!(
        "{CUBES}d = a.distance(b)\nresult = box(d, 1, 1)\nexpect(result, bbox=[10, 1, 1])\n"
    ));
    assert!(m.checks.iter().all(|c| c.passed()), "{:?}", m.checks);
}

// ---- expect on a number -------------------------------------------------------------------

#[test]
fn a_passing_distance_check_is_listed_as_ok() {
    let src = format!("{PLATE}expect(distance({H1}, {H2}), 30)\n");
    let m = ok(&src);
    assert_eq!(m.checks.len(), 1);
    assert_eq!(m.checks[0].quantity, "distance");
    assert!(m.checks[0].passed());
    let o = observe(&src);
    let line = o
        .lines()
        .find(|l| l.contains("expect ok"))
        .unwrap_or_else(|| panic!("no `expect ok` line in:\n{o}"));
    mentions(line, &["distance"]);
}

#[test]
fn a_failed_distance_check_is_a_report_line_not_an_error() {
    let src = format!("{PLATE}expect(distance({H1}, {H2}), 31)\n");
    let m = ok(&src);
    let c = &m.checks[0];
    assert!(!c.passed());
    assert_eq!((c.pos.line, c.pos.col), (4, 1));
    assert!((c.expected - 31.0).abs() < 1e-12);
    let o = observe(&src);
    let line = o
        .lines()
        .find(|l| l.contains("expect FAILED"))
        .unwrap_or_else(|| panic!("no `expect FAILED` line in:\n{o}"));
    mentions(
        line,
        &[
            "line 4, col 1",
            "distance 30",
            "expected 31",
            "-1",
            "-3.23 %",
        ],
    );
}

#[test]
fn tolerance_of_the_number_form_is_relative() {
    let pass = ok(&format!(
        "{PLATE}expect(distance({H1}, {H2}), 30.02)\nexpect(distance({H1}, {H2}), 31, tol=0.05)\n"
    ));
    assert!(pass.checks.iter().all(|c| c.passed()), "{:?}", pass.checks);
}

#[test]
fn any_number_can_be_checked() {
    // The last line gives the program its output shape.
    let m = ok("x = 2 * 3\nexpect(x + 1, 7)\nx.expect(6)\nresult = box(1, 1, 1)\n");
    assert_eq!(m.checks.len(), 2);
    assert!(m.checks.iter().all(|c| c.passed()), "{:?}", m.checks);
    assert_eq!(m.checks[0].quantity, "value");
    assert_eq!((m.checks[1].pos.line, m.checks[1].pos.col), (3, 3));
}

// ---- errors -------------------------------------------------------------------------------

#[test]
fn a_selection_of_several_items_is_ambiguous() {
    let e = fails(&format!(
        "{CUBE}d = distance(c.faces(\"|Z\"), c.face(\">X\"))\n"
    ));
    assert_eq!((e.line, e.col), (2, 14), "{e}");
    mentions(&e.to_string(), &["2 faces", "face("]);
}

#[test]
fn an_empty_selection_fails_at_the_selector() {
    // Regression guard: the selector already rejects an empty selection.
    let e = fails(&format!(
        "{CUBE}d = distance(c.faces(type=\"cylinder\"), c)\n"
    ));
    assert_eq!(e.line, 2, "{e}");
    mentions(&e.to_string(), &["no faces match"]);
}

#[test]
fn wrong_argument_types_are_errors() {
    let e = fails(&format!("{CUBE}d = distance(c, \"top\")\n"));
    assert_eq!((e.line, e.col), (2, 17), "{e}");
    mentions(&e.to_string(), &["distance", "a string"]);
    let e = fails(&format!("{CUBE}d = distance(c, XY)\n"));
    assert_eq!((e.line, e.col), (2, 17), "{e}");
    mentions(&e.to_string(), &["distance", "a plane"]);
}

#[test]
fn a_missing_argument_is_an_error() {
    let e = fails(&format!("{CUBE}d = distance(c)\n"));
    assert_eq!((e.line, e.col), (2, 5), "{e}");
    mentions(&e.to_string(), &["distance", "two"]);
}

#[test]
fn a_bad_expected_value_is_an_error() {
    let e = fails(&format!("{CUBES}expect(distance(a, b), \"10\")\n"));
    assert_eq!((e.line, e.col), (3, 24), "{e}");
    mentions(&e.to_string(), &["number", "a string"]);
    let e = fails(&format!("{CUBES}expect(distance(a, b))\n"));
    assert_eq!((e.line, e.col), (3, 1), "{e}");
    mentions(&e.to_string(), &["expected value"]);
}

#[test]
fn shape_keywords_on_a_number_are_errors() {
    let e = fails(&format!("{CUBES}expect(distance(a, b), 10, volume=3)\n"));
    assert_eq!((e.line, e.col), (3, 28), "{e}");
    mentions(&e.to_string(), &["volume", "tol"]);
}

// ---- review checks ------------------------------------------------------------------------

/// A fillet is a partial cylinder, not a hole: it touches the face it is tangent to.
/// Provenance: the r 2 fillet of the vertical edge at (40, 0) is tangent to the face x = 40,
/// so their minimum distance is 0 (its axis is 2 from that face).
#[test]
fn a_fillet_face_is_not_measured_from_its_axis() {
    let p = "b = box(40, 40, 10)\nr = b.fillet(b.edges(\"|Z\"), 2)\n";
    let d = measured(
        p,
        "r.face(type=\"cylinder\", min_x=35, max_y=10)",
        "r.face(\">X\")",
    );
    assert!(d.abs() < 1e-6, "got {d}, want 0");
}
