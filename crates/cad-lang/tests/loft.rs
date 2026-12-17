//! T063 acceptance checks: `loft`, `loft_add`, `loft_cut`.
//!
//! Provenance of expected values: analytic.
//! - Frustum of a cone, radii R and r, height h: V = π·h·(R² + R·r + r²)/3.
//!   Circle r 10 at z 0 to circle r 5 at z 20: π·20·(100 + 50 + 25)/3 = 3500π/3.
//! - Frustum of a pyramid, base areas A1, A2, height h: V = h·(A1 + √(A1·A2) + A2)/3.
//!   Square 20 at z 0 to square 10 at z 30: 30·(400 + 200 + 100)/3 = 7000.
//! - Three equal circles r 5 at z 0, 10, 20: cylinder π·25·20 = 500π.
//!   build123d `loft` gives the same values (probe in the T063 task Research).
//! - Plate 20 × 20 × 5 plus a frustum r 5 → r 3 over h 10: 2000 + π·10·(25 + 15 + 9)/3.
//! - Cube 20 minus a pyramid frustum, square 10 at z 20 to square 4 at z 10:
//!   8000 − 10·(100 + 40 + 16)/3 = 8000 − 520.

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

fn assert_bbox(m: &Metrics, min: [f64; 3], max: [f64; 3]) {
    for i in 0..3 {
        assert!(
            (m.bbox.min[i] - min[i]).abs() < 1e-5 && (m.bbox.max[i] - max[i]).abs() < 1e-5,
            "bbox {:?}..{:?}, expected {min:?}..{max:?}",
            m.bbox.min,
            m.bbox.max
        );
    }
}

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    assert!(
        words.iter().any(|w| text.contains(w)),
        "error {text:?} mentions none of {words:?}"
    );
}

const CONE_FRUSTUM: f64 = 3500.0 * PI / 3.0;

// ---- loft -------------------------------------------------------------------------------

#[test]
fn circle_frustum_ruled() {
    for line in [
        "s = loft([circle(10), circle(5, plane=XY.offset(20))], ruled=true)",
        "s = loft(profiles=[circle(10), circle(5, plane=XY.offset(20))], ruled=true)",
        "s = thru_sections([circle(10), circle(5, plane=XY.offset(20))], ruled=true)",
    ] {
        let m = metrics(&format!("{line}\n"));
        assert_close(m.volume, CONE_FRUSTUM);
        assert_bbox(&m, [-10.0, -10.0, 0.0], [10.0, 10.0, 20.0]);
    }
}

#[test]
fn circle_frustum_smooth() {
    // Two sections: the smooth loft is the same frustum.
    let m = metrics("s = loft([circle(10), circle(5, plane=XY.offset(20))])\n");
    assert_close(m.volume, CONE_FRUSTUM);
}

#[test]
fn square_frustum_ruled() {
    let m = metrics(
        "s = loft([rect(20, 20, center=true), rect(10, 10, plane=XY.offset(30), center=true)], \
         ruled=true)\n",
    );
    assert_close(m.volume, 7000.0);
    assert_bbox(&m, [-10.0, -10.0, 0.0], [10.0, 10.0, 30.0]);
    // Four trapezoid sides and two caps.
    assert_eq!(m.faces, 6);
}

#[test]
fn three_equal_circles_make_a_cylinder() {
    for ruled in ["false", "true"] {
        let m = metrics(&format!(
            "s = loft([circle(5), circle(5, plane=XY.offset(10)), \
             circle(5, plane=XY.offset(20))], ruled={ruled})\n"
        ));
        assert_close(m.volume, 500.0 * PI);
        assert_bbox(&m, [-5.0, -5.0, 0.0], [5.0, 5.0, 20.0]);
    }
}

#[test]
fn section_plane_normal_direction_does_not_matter() {
    // The top circle's plane faces down; the loft is the same frustum.
    let m = metrics(
        "s = loft([circle(10), circle(5, plane=plane(origin=[0, 0, 20], normal=[0, 0, -1]))], \
         ruled=true)\n",
    );
    assert_close(m.volume, CONE_FRUSTUM);
}

#[test]
fn sections_can_be_named_values() {
    let m = metrics(
        "base = circle(10)\ntop = circle(5, plane=XY.offset(20))\ns = loft([base, top], ruled=true)\n",
    );
    assert_close(m.volume, CONE_FRUSTUM);
}

#[test]
fn square_to_round_is_one_valid_solid() {
    // Volume of this transition is checked by the golden part; here only validity and bbox.
    let m = metrics("s = loft([rect(20, 20, center=true), circle(8, plane=XY.offset(25))])\n");
    assert_bbox(&m, [-10.0, -10.0, 0.0], [10.0, 10.0, 25.0]);
}

#[test]
fn lofted_faces_carry_the_statement_name() {
    let m = ok(
        "s = loft([rect(20, 20), rect(10, 10, plane=plane(origin=[5, 5, 30], normal=Z))], ruled=true)\n\
                sel = s.faces(created_by=s)\n",
    );
    assert_eq!(m.selection("sel").unwrap().items.len(), 6);
}

// ---- loft_add / loft_cut ----------------------------------------------------------------

#[test]
fn loft_add_joins_the_part() {
    let want = 2000.0 + PI * 10.0 * (25.0 + 15.0 + 9.0) / 3.0;
    for line in [
        "r = plate.loft_add([circle(5, at=[10, 10], plane=XY.offset(5)), circle(3, at=[10, 10], plane=XY.offset(15))], ruled=true)",
        "r = loft_add(plate, [circle(5, at=[10, 10], plane=XY.offset(5)), circle(3, at=[10, 10], plane=XY.offset(15))], ruled=true)",
    ] {
        let m = metrics(&format!("plate = box(20, 20, 5)\n{line}\n"));
        assert_close(m.volume, want);
        assert_bbox(&m, [0.0, 0.0, 0.0], [20.0, 20.0, 15.0]);
    }
}

#[test]
fn loft_add_new_faces_carry_the_statement_name() {
    // The plate keeps its own faces; the loft brings its side and its top cap.
    let m = ok("plate = box(20, 20, 5)\n\
                r = plate.loft_add([circle(5, at=[10, 10], plane=XY.offset(5)), circle(3, at=[10, 10], plane=XY.offset(15))], ruled=true)\n\
                sel = r.faces(created_by=r)\n\
                old = r.faces(created_by=plate)\n");
    assert_eq!(m.selection("sel").unwrap().items.len(), 2);
    assert_eq!(m.selection("old").unwrap().items.len(), 6);
}

#[test]
fn loft_add_that_does_not_touch_is_an_error() {
    let e = err("plate = box(20, 20, 5)\n\
                 r = plate.loft_add([circle(5, at=[10, 10], plane=XY.offset(30)), circle(3, at=[10, 10], plane=XY.offset(40))])\n");
    assert_eq!(e.line, 2, "{e}");
    assert_mentions(&e, &["touch", "share"]);
}

#[test]
fn loft_cut_removes_material() {
    let m = metrics(
        "cube = box(20, 20, 20)\n\
         r = cube.loft_cut([rect(10, 10, plane=plane(origin=[5, 5, 20], normal=Z)), rect(4, 4, plane=plane(origin=[8, 8, 10], normal=Z))], ruled=true)\n",
    );
    assert_close(m.volume, 8000.0 - 520.0);
}

#[test]
fn loft_cut_that_removes_nothing_is_an_error() {
    let e = err("cube = box(20, 20, 20)\n\
                 r = cube.loft_cut([circle(2, at=[50, 50], plane=XY.offset(30)), circle(1, at=[50, 50], plane=XY.offset(40))])\n");
    assert_eq!(e.line, 2, "{e}");
    assert_mentions(&e, &["nothing"]);
}

// ---- negative checks --------------------------------------------------------------------

#[test]
fn one_profile_is_an_error() {
    let e = err("s = loft([circle(5)])\n");
    // At the function name.
    assert_eq!((e.line, e.col), (1, 5), "{e}");
    assert_mentions(&e, &["at least two", "at least 2"]);
}

#[test]
fn two_profiles_on_the_same_plane_are_an_error() {
    let e = err("s = loft([circle(10), circle(5, at=[30, 0])])\n");
    // At the second item.
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions(&e, &["same plane"]);
    assert!(
        e.hint.contains("offset") || e.hint.contains("plane="),
        "{e}"
    );
}

#[test]
fn profile_with_a_hole_is_an_error() {
    let e = err("ring = circle(10) - circle(3)\n\
                 s = loft([ring, circle(5, plane=XY.offset(20))])\n");
    assert_eq!((e.line, e.col), (2, 11), "{e}");
    assert_mentions(&e, &["hole"]);
    assert_mentions(&e, &["not supported", "unsupported"]);
}

#[test]
fn crossing_sections_are_an_error() {
    // build123d returns a "valid" solid of volume 0 for these sections.
    let e = err("s = loft([rect(20, 20, center=true), rect(20, 20, plane=XZ, center=true)])\n");
    assert_eq!((e.line, e.col), (1, 38), "{e}");
    assert_mentions(&e, &["cross"]);
}

#[test]
fn sections_that_go_back_are_an_error() {
    // z 0 → 20 → 10: the loft folds back over itself; build123d returns a "valid" but
    // self-overlapping solid.
    let e = err(
        "s = loft([circle(10), circle(10, plane=XY.offset(20)), circle(5, plane=XY.offset(10))])\n",
    );
    // At the third item.
    assert_eq!((e.line, e.col), (1, 56), "{e}");
    assert_mentions(&e, &["back", "fold"]);
}

#[test]
fn solid_in_the_list_is_an_error() {
    let e = err("s = loft([circle(10), box(5, 5, 5)])\n");
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions(&e, &["profile"]);
}

#[test]
fn not_a_list_is_an_error() {
    let e = err("s = loft(circle(10))\n");
    assert_mentions(&e, &["list"]);
}

#[test]
fn tiny_loft_is_not_rejected() {
    // Review check: a real loft at micro scale must not be taken for an empty one.
    // Cylinder r 0.0005, h 0.0005: V = π·(5e-4)²·5e-4 ≈ 3.9e-10 (analytic).
    let m = metrics("s = loft([circle(0.0005), circle(0.0005, plane=XY.offset(0.0005))])\n");
    let want = PI * 1.25e-10;
    assert!(
        ((m.volume - want) / want).abs() < 1e-6,
        "got {}, expected {want}",
        m.volume
    );
}
