//! T059 acceptance checks: `hull(items)`, the convex hull profile of circles and points.
//!
//! Provenance of expected values: analytic. A profile area is measured as the volume of the
//! profile extruded by 1 mm.
//! - belt of two disks r1 ≥ r2 with centres at distance d (convex hull of the two disks):
//!   the outer tangents make the angle β = asin((r1 − r2)/d) with the centre line. The hull
//!   is two right trapezoids (centre, tangent point, tangent point, centre; parallel sides r1
//!   and r2, height = tangent length d·cos β) plus the sector of disk 1 of angle π + 2β and
//!   the sector of disk 2 of angle π − 2β:
//!   A = (r1 + r2)·d·cos β + ½·r1²·(π + 2β) + ½·r2²·(π − 2β).
//!   r1 = r2 = r gives 2·r·d + π·r²; r2 = 0 is a disk and a point.
//! - a disk inside another adds nothing: area π·r².
//! - three points: the triangle, ½·|cross product|.
//! - disk r 10 at the origin with disks r 1 at (0, ±15): the two belts (big–top,
//!   big–bottom) overlap only in the big disk (their tangent points on the big disk are at
//!   y = ±10·sin β = ±6), and the line tangent to both small disks (x = ±1) cuts the big
//!   disk, so the hull is the union of the belts: 2·belt(10, 1, 15) − π·10². The big disk
//!   appears twice on the hull boundary.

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

fn assert_mentions_all(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "error {text:?} does not mention {w:?}"
        );
    }
}

/// Area of the convex hull of two disks (r1 ≥ r2, centres at distance d); see the header.
fn belt(r1: f64, r2: f64, d: f64) -> f64 {
    let beta = ((r1 - r2) / d).asin();
    (r1 + r2) * d * beta.cos()
        + 0.5 * r1 * r1 * (PI + 2.0 * beta)
        + 0.5 * r2 * r2 * (PI - 2.0 * beta)
}

#[test]
fn two_equal_circles() {
    assert_close(
        area("hull([circle(10), circle(10, at=[50, 0])])"),
        PI * 100.0 + 50.0 * 20.0,
    );
    // The boundary is 2 arcs and 2 tangent lines: 4 side faces + top + bottom.
    let m = metrics("result = extrude(hull([circle(10), circle(10, at=[50, 0])]), 1)\n");
    assert_eq!(m.faces, 6, "{m:?}");
}

#[test]
fn two_circles_of_different_size() {
    let want = belt(30.0, 12.5, 125.0);
    assert_close(area("hull([circle(30), circle(12.5, at=[125, 0])])"), want);
    // Order and direction do not matter.
    assert_close(
        area("hull([circle(12.5, at=[0, 0]), circle(30, at=[-125, 0])])"),
        want,
    );
    // Rotated centre line: same distance 125 = |(75, 100)|.
    assert_close(
        area("hull([circle(30, at=[10, 10]), circle(12.5, at=[85, 110])])"),
        want,
    );
}

#[test]
fn aliases() {
    let want = PI * 100.0 + 50.0 * 20.0;
    assert_close(
        area("convex_hull([circle(10), circle(10, at=[50, 0])])"),
        want,
    );
    assert_close(area("belt([circle(10), circle(10, at=[50, 0])])"), want);
}

#[test]
fn circle_inside_another_adds_nothing() {
    assert_close(
        area("hull([circle(30), circle(5, at=[10, 0])])"),
        PI * 900.0,
    );
    assert_close(
        area("hull([circle(5, at=[10, 0]), circle(30), [20, 5]])"),
        PI * 900.0,
    );
}

#[test]
fn three_points_make_a_triangle() {
    assert_close(area("hull([[0, 0], [40, 0], [0, 30]])"), 600.0);
    // A point inside the triangle adds nothing.
    assert_close(area("hull([[0, 0], [40, 0], [5, 5], [0, 30]])"), 600.0);
}

#[test]
fn circle_and_point() {
    assert_close(area("hull([circle(10), [30, 0]])"), belt(10.0, 0.0, 30.0));
}

#[test]
fn collinear_circles_skip_the_middle_one() {
    let src =
        "result = extrude(hull([circle(10), circle(10, at=[25, 0]), circle(10, at=[50, 0])]), 1)\n";
    let m = metrics(src);
    assert_close(m.volume, PI * 100.0 + 50.0 * 20.0);
}

#[test]
fn big_circle_appears_twice_on_the_hull() {
    assert_close(
        area("hull([circle(1, at=[0, 15]), circle(10), circle(1, at=[0, -15])])"),
        2.0 * belt(10.0, 1.0, 15.0) - PI * 100.0,
    );
}

/// Review check: with only points, `plane=` places the hull.
#[test]
fn points_on_a_given_plane() {
    let m = metrics("result = extrude(hull([[0, 0], [40, 0], [0, 30]], plane=XY.offset(7)), 1)\n");
    assert_close(m.volume, 600.0);
    assert!((m.bbox.min[2] - 7.0).abs() < 1e-6, "{m:?}");
}

#[test]
fn hull_on_the_plane_of_the_circles() {
    let src = "p = XY.offset(5)\n\
               result = extrude(hull([circle(10, plane=p), circle(10, at=[50, 0], plane=p)]), 2)\n";
    let m = metrics(src);
    assert_close(m.volume, 2.0 * (PI * 100.0 + 1000.0));
    assert!((m.bbox.min[2] - 5.0).abs() < 1e-6, "{m:?}");
    assert!((m.bbox.max[0] - 60.0).abs() < 1e-6, "{m:?}");
    // Points are in the coordinates of that plane.
    let src = "p = XY.offset(5)\nresult = extrude(hull([circle(10, plane=p), [30, 0]]), 2)\n";
    let m = metrics(src);
    assert_close(m.volume, 2.0 * belt(10.0, 0.0, 30.0));
    assert!((m.bbox.min[2] - 5.0).abs() < 1e-6, "{m:?}");
}

const PLATE: &str = "plate = box(100, 60, 10).move(-20, -30, 0)\ntop = XY.offset(10)\n\
                     arm = hull([circle(10, plane=top), circle(5, at=[50, 0], plane=top)])\n";

#[test]
fn works_with_pad_and_pocket() {
    let a = belt(10.0, 5.0, 50.0);
    let m = metrics(&format!("{PLATE}result = plate.pad(arm, 4)\n"));
    assert_close(m.volume, 60000.0 + 4.0 * a);
    assert!((m.bbox.max[2] - 14.0).abs() < 1e-6, "{m:?}");
    let m = metrics(&format!("{PLATE}result = plate.pocket(arm, 4)\n"));
    assert_close(m.volume, 60000.0 - 4.0 * a);
    assert_eq!(m.solids, 1);
}

#[test]
fn works_with_profile_booleans() {
    // Hull minus a hole in each boss.
    assert_close(
        area("hull([circle(30), circle(12.5, at=[125, 0])]) - circle(15) - circle(6, at=[125, 0])"),
        belt(30.0, 12.5, 125.0) - PI * 225.0 - PI * 36.0,
    );
}

#[test]
fn fewer_than_two_items_is_an_error() {
    let e = err("result = hull([circle(10)])\n");
    // At the function name.
    assert_eq!((e.line, e.col), (1, 10), "{e}");
    assert_mentions_all(&e, &["hull", "two"]);
    let e = err("result = hull([])\n");
    assert_eq!((e.line, e.col), (1, 10), "{e}");
}

#[test]
fn items_on_different_planes_are_an_error() {
    let e = err("result = hull([circle(10), circle(10, at=[50, 0], plane=XZ)])\n");
    // At the second item: `result = hull([` is 15 characters, `circle(10), ` 12.
    assert_eq!((e.line, e.col), (1, 28), "{e}");
    assert_mentions_all(&e, &["hull", "plane"]);
}

#[test]
fn collinear_points_are_an_error() {
    let e = err("result = hull([[0, 0], [10, 0], [30, 0]])\n");
    assert_eq!((e.line, e.col), (1, 10), "{e}");
    assert_mentions_all(&e, &["hull", "area"]);
    // The same point twice has no area either.
    let e = err("result = hull([[5, 5], [5, 5]])\n");
    assert_eq!((e.line, e.col), (1, 10), "{e}");
    assert_mentions_all(&e, &["hull", "area"]);
}

#[test]
fn other_items_are_an_error() {
    // A profile with an edge that is no line and no arc: at the item.
    let e = err("result = hull([circle(10), ellipse(5, 3)])\n");
    assert_eq!((e.line, e.col), (1, 28), "{e}");
    assert_mentions_all(&e, &["hull", "circle"]);
    // A 3D point.
    let e = err("result = hull([circle(10), [1, 2, 3]])\n");
    assert_eq!((e.line, e.col), (1, 28), "{e}");
    // Not a list.
    let e = err("result = hull(circle(10))\n");
    assert_eq!(e.line, 1, "{e}");
    assert_mentions_all(&e, &["hull", "list"]);
}
