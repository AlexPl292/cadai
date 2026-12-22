//! T058 acceptance checks: `a + b`, `a - b`, `a & b` on profiles, and `fillet2d(profile, r)`.
//!
//! Provenance of expected values: analytic. A profile area is measured as the volume of the
//! profile extruded by 1 mm.
//! - cross of rect 60 × 40 and rect 40 × 60, both centred: 60·40 + 40·60 − 40·40 (overlap).
//! - rect 60 × 40 minus a circle r 10 inside: 2400 − π·10².
//! - rect 60 × 40 at the origin & circle r 30 at the origin: a quarter disk π·30²/4 (r 30 fits
//!   in both sides).
//! - a fillet of radius r at a 90° corner: a convex corner loses r² − π·r²/4 = (1 − π/4)·r²,
//!   a concave corner gains the same amount. A rect has 4 convex corners: 2400 − (4 − π)·25.
//! - the L of rect 60 × 20 and rect 20 × 60 (both at the origin): 1200 + 1200 − 400 = 2000;
//!   5 convex corners and 1 concave corner at [20, 20].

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
    m
}

/// Area of the profile expression `expr`: the volume of the profile extruded by 1.
fn area(prelude: &str, expr: &str) -> f64 {
    let m = metrics(&format!("{prelude}result = extrude({expr}, 1)\n"));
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

fn assert_mentions_all(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "error {text:?} does not mention {w:?}"
        );
    }
}

/// Area a fillet of radius `r` cuts from (or adds to) a 90° corner.
fn corner(r: f64) -> f64 {
    (1.0 - PI / 4.0) * r * r
}

const L: &str = "l = rect(60, 20) + rect(20, 60)\n";

#[test]
fn union_of_two_rects_is_a_cross() {
    assert_close(
        area("", "rect(60, 40, center=true) + rect(40, 60, center=true)"),
        60.0 * 40.0 + 40.0 * 60.0 - 40.0 * 40.0,
    );
}

#[test]
fn difference_cuts_a_hole() {
    assert_close(
        area("", "rect(60, 40) - circle(10, at=[30, 20])"),
        2400.0 - PI * 100.0,
    );
}

#[test]
fn intersection_keeps_the_common_area() {
    assert_close(area("", "rect(60, 40) & circle(30)"), PI * 900.0 / 4.0);
}

#[test]
fn union_of_an_l_is_one_profile() {
    assert_close(area(L, "l"), 2000.0);
}

#[test]
fn boolean_keeps_the_plane() {
    let m = metrics(
        "p = XY.offset(5)\n\
         result = extrude(rect(10, 10, plane=p) + circle(5, plane=p), 2)\n",
    );
    assert!((m.bbox.min[2] - 5.0).abs() < 1e-6, "{m:?}");
    assert!((m.bbox.max[2] - 7.0).abs() < 1e-6, "{m:?}");
    assert_close(m.volume, 2.0 * (100.0 + PI * 25.0 * 3.0 / 4.0));
}

#[test]
fn boolean_profile_works_with_pocket_and_pad() {
    // A slot 20 × 10 with round ends r 5 (rect x 20..40, y 15..25 on the top face).
    let m = metrics(
        "blank = box(60, 40, 10)\n\
         p = plane([20, 15, 10], Z)\n\
         slot = rect(20, 10, plane=p) + circle(5, at=[0, 5], plane=p) + circle(5, at=[20, 5], plane=p)\n\
         result = blank.pocket(slot, 4)\n",
    );
    assert_close(m.volume, 24000.0 - 4.0 * (200.0 + PI * 25.0));
    let m = metrics(
        "blank = box(60, 40, 10)\n\
         p = plane([0, 0, 10], Z)\n\
         ring = rect(20, 20, plane=p) - circle(5, at=[10, 10], plane=p)\n\
         result = blank.pad(ring, 3)\n",
    );
    assert_close(m.volume, 24000.0 + 3.0 * (400.0 - PI * 25.0));
}

#[test]
fn fillet2d_rounds_every_corner_of_a_rect() {
    let want = 2400.0 - (4.0 - PI) * 25.0;
    for expr in [
        "fillet2d(rect(60, 40), 5)",
        "rect(60, 40).fillet2d(5)",
        "fillet2d(rect(60, 40), radius=5)",
        "rect(60, 40).fillet(5)",
        "fillet(rect(60, 40), 5)",
    ] {
        assert_close(area("", expr), want);
    }
}

#[test]
fn fillet2d_at_the_concave_corner_adds_area() {
    assert_close(area(L, "l.fillet2d(3, at=[20, 20])"), 2000.0 + corner(3.0));
}

#[test]
fn fillet2d_rounds_convex_and_concave_corners() {
    assert_close(
        area(L, "l.fillet2d(3)"),
        2000.0 - 5.0 * corner(3.0) + corner(3.0),
    );
}

#[test]
fn fillet2d_at_a_list_of_points() {
    assert_close(
        area("", "rect(60, 40).fillet2d(5, at=[[0, 0], [60, 40]])"),
        2400.0 - 2.0 * corner(5.0),
    );
}

#[test]
fn fillet2d_skips_smooth_joints() {
    // A rect with a half circle on its right side: only the two left corners are corners;
    // the joints of the rect and the arc are tangent.
    let want = 40.0 * 20.0 + PI * 100.0 / 2.0 - 2.0 * corner(2.0);
    assert_close(
        area("", "(rect(40, 20) + circle(10, at=[40, 10])).fillet2d(2)"),
        want,
    );
}

#[test]
fn profiles_on_different_planes_are_an_error() {
    let src = "result = rect(10, 10) + rect(10, 10, plane=XY.offset(5))\n";
    let e = err(src);
    // At the operator.
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions_all(&e, &["plane"]);
    let e = err("result = rect(10, 10) - circle(3, plane=XZ)\n");
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions_all(&e, &["plane"]);
}

#[test]
fn union_of_separate_profiles_gives_two_regions() {
    // T219: a union may leave several regions. Analytic: 10 · 10 + π·3².
    let m = metrics("result = extrude(rect(10, 10) + circle(3, at=[30, 30]), 1)\n");
    assert_eq!(m.solids, 2);
    assert_close(m.volume, 100.0 + 9.0 * PI);
}

#[test]
fn difference_that_splits_gives_two_regions() {
    // T073: a cut may leave several regions. Analytic: two 10 × 10 regions, area 200.
    let m =
        metrics("result = extrude(rect(30, 10) - rect(10, 30, plane=plane([10, -10, 0], Z)), 1)\n");
    assert_eq!(m.solids, 2);
    assert_close(m.volume, 200.0);
}

#[test]
fn empty_intersection_is_an_error() {
    let e = err("result = rect(10, 10) & circle(2, at=[30, 30])\n");
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions_all(&e, &["no area"]);
}

#[test]
fn profile_and_solid_do_not_mix() {
    let e = err("result = rect(10, 10) + box(1, 1, 1)\n");
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions_all(&e, &["profile"]);
}

#[test]
fn fillet2d_radius_too_large_is_an_error() {
    let e = err("result = rect(10, 10).fillet2d(6)\n");
    // At the method name.
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions_all(&e, &["fillet2d", "6", "radius"]);
}

#[test]
fn fillet2d_radius_not_positive_is_an_error() {
    for r in ["0", "-1"] {
        let e = err(&format!("result = rect(10, 10).fillet2d({r})\n"));
        // At the argument.
        assert_eq!((e.line, e.col), (1, 32), "{e}");
        assert_mentions_all(&e, &["fillet2d", "radius"]);
    }
}

#[test]
fn fillet2d_point_far_from_corners_is_an_error() {
    let e = err("result = rect(60, 40).fillet2d(5, at=[30, 20])\n");
    // At the `at=` name.
    assert_eq!((e.line, e.col), (1, 35), "{e}");
    assert_mentions_all(&e, &["corner", "[30, 20]"]);
}

#[test]
fn fillet2d_of_a_circle_is_an_error() {
    let e = err("result = circle(10).fillet2d(2)\n");
    assert_eq!(e.line, 1, "{e}");
    assert_mentions_all(&e, &["corner"]);
}

#[test]
fn failed_profile_operations_keep_nothing() {
    // The failing statement does not bind its name; the program stops there.
    let e = err("a = rect(10, 10)\nb = a.fillet2d(6)\nresult = extrude(b, 1)\n");
    assert_eq!(e.line, 2, "{e}");
    let e = err("a = rect(10, 10)\nb = a & circle(1, at=[30, 0])\nresult = extrude(b, 1)\n");
    assert_eq!(e.line, 2, "{e}");
}

/// Review check: `fillet2d` works on a profile with a hole. Analytic: rect 20 × 20 (400)
/// minus the hole; a convex outer corner loses (1 − π/4)·r²; a corner of a square hole is
/// concave for the material, so rounding it gives that area back to the material.
#[test]
fn fillet2d_of_a_profile_with_a_hole() {
    assert_close(
        area("", "(rect(20, 20) - circle(3, at=[10, 10])).fillet2d(1)"),
        400.0 - 9.0 * PI - 4.0 * corner(1.0),
    );
    let holed = "h = rect(20, 20) - rect(6, 6, plane=plane([7, 7, 0], Z))\n";
    assert_close(
        area(holed, "h.fillet2d(1, at=[0, 0])"),
        400.0 - 36.0 - corner(1.0),
    );
    assert_close(
        area(holed, "h.fillet2d(1, at=[7, 7])"),
        400.0 - 36.0 + corner(1.0),
    );
}

/// Review check: a union of overlapping profiles on one plane drawn with opposite normals
/// is one region. Analytic: area = 400 + 400 − overlap; the second rect's place on the −Z
/// plane is read from its own bounding box (a placement fact, not the value under test).
#[test]
fn union_of_profiles_with_opposite_normals() {
    let flipped = metrics("result = extrude(rect(20, 20, plane=plane([0, 10, 0], -Z)), 1)\n");
    let bb = flipped.bbox;
    let overlap_x = (20.0f64.min(bb.max[0]) - 0.0f64.max(bb.min[0])).max(0.0);
    let overlap_y = (20.0f64.min(bb.max[1]) - 0.0f64.max(bb.min[1])).max(0.0);
    let want = 800.0 - overlap_x * overlap_y;
    assert!(
        overlap_x * overlap_y > 0.0,
        "test setup: the rects must overlap {bb:?}"
    );
    assert_close(
        area(
            "",
            "rect(20, 20) + rect(20, 20, plane=plane([0, 10, 0], -Z))",
        ),
        want,
    );
}
