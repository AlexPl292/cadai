//! T017 acceptance checks (language part): profiles on planes, extrude, pad, pocket.
//!
//! Provenance of expected values: analytic.
//! - Plane conventions (build123d `Plane`): local y = normal × x_dir. XY: x = +X, normal +Z.
//!   XZ: x = +X, normal −Y, local y = +Z. YZ: x = +Y, normal +X, local y = +Z.
//!   `plane(origin=[0,0,4], normal=Z, x_dir=Y)`: local y = Z × Y = −X.
//! - Volumes are area × distance: rectangle w·h, disk πr², L polygon 40·5 + 5·25 = 325,
//!   slot 10·8 + π·4² = 80 + 16π.
//! - Plate `rect(60, 30, center=true)` extruded 8: V = 14400, z ∈ [0, 8].
//!   pad r = 8, 10 high: + 640π. Pocket 10 × 10, 3 deep: − 300. Through hole r = 4: − 128π.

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
    OcctKernel.metrics(ok(src).result()).unwrap()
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

const PLATE: &str = "plate = extrude(rect(60, 30, center=true), 8)\n";

// ---- profiles and planes ----------------------------------------------------------------

#[test]
fn rect_extrude_forms() {
    for src in [
        "p = rect(10, 5)\ns = extrude(p, 3)\n",
        "s = rect(10, 5).extrude(3)\n",
        "s = extrude(rectangle(10, 5), distance=3)\n",
    ] {
        let m = metrics(src);
        assert!(m.valid);
        assert_close(m.volume, 150.0);
        assert_bbox(&m, [0.0, 0.0, 0.0], [10.0, 5.0, 3.0]);
    }
}

#[test]
fn rect_center_true_centers_on_the_plane_origin() {
    let m = metrics("s = rect(10, 5, center=true).extrude(3)\n");
    assert_bbox(&m, [-5.0, -2.5, 0.0], [5.0, 2.5, 3.0]);
}

#[test]
fn circle_at_a_point() {
    let m = metrics("s = circle(2, at=[3, 4]).extrude(5)\n");
    assert_close(m.volume, 20.0 * PI);
    assert_bbox(&m, [1.0, 2.0, 0.0], [5.0, 6.0, 5.0]);
    assert_eq!(m.face_types.cylinder, 1);
}

#[test]
fn negative_distance_extrudes_to_the_other_side() {
    let m = metrics("s = rect(10, 5).extrude(-3)\n");
    assert_close(m.volume, 150.0);
    assert_bbox(&m, [0.0, 0.0, -3.0], [10.0, 5.0, 0.0]);
}

#[test]
fn polygon_on_xz_extruded_symmetric() {
    let m = metrics(
        "l = polygon([[0, 0], [40, 0], [40, 5], [5, 5], [5, 30], [0, 30]], plane=XZ)\n\
         s = l.extrude(20, symmetric=true)\n",
    );
    assert_close(m.volume, 6500.0);
    assert_bbox(&m, [0.0, -10.0, 0.0], [40.0, 10.0, 30.0]);
    assert_eq!(m.faces, 8);
}

#[test]
fn xz_positive_distance_goes_to_minus_y() {
    let m = metrics("s = rect(10, 5, plane=XZ).extrude(2)\n");
    assert_bbox(&m, [0.0, -2.0, 0.0], [10.0, 0.0, 5.0]);
}

#[test]
fn yz_and_offset_planes() {
    let m = metrics("s = rect(10, 5, plane=YZ).extrude(2)\n");
    assert_bbox(&m, [0.0, 0.0, 0.0], [2.0, 10.0, 5.0]);
    let m = metrics("s = rect(10, 5, plane=XY.offset(7)).extrude(3)\n");
    assert_bbox(&m, [0.0, 0.0, 7.0], [10.0, 5.0, 10.0]);
    let m = metrics("s = rect(10, 5, plane=offset(YZ, -4)).extrude(2)\n");
    assert_bbox(&m, [-4.0, 0.0, 0.0], [-2.0, 10.0, 5.0]);
}

#[test]
fn custom_plane_uses_normal_cross_x_dir_as_local_y() {
    let m = metrics(
        "pl = plane(origin=[0, 0, 4], normal=Z, x_dir=Y)\ns = rect(10, 5, plane=pl).extrude(1)\n",
    );
    assert_bbox(&m, [-5.0, 0.0, 4.0], [0.0, 10.0, 5.0]);
}

#[test]
fn polyline_with_arcs_makes_a_slot() {
    let src = "slot = polyline([[15, -4], [25, -4], arc([29, 0], [25, 4]), [15, 4], \
               arc([11, 0], [15, -4])])\ns = slot.extrude(2)\n";
    let m = metrics(src);
    assert_close(m.volume, 2.0 * (80.0 + 16.0 * PI));
    assert_bbox(&m, [11.0, -4.0, 0.0], [29.0, 4.0, 2.0]);
    assert_eq!(m.face_types.cylinder, 2);
}

#[test]
fn point_lists_can_be_variables() {
    let m = metrics("pts = [[0, 0], [10, 0], [0, 6]]\ns = polygon(pts).extrude(1)\n");
    assert_close(m.volume, 30.0);
}

#[test]
fn extruded_faces_carry_the_statement_name() {
    let m = ok("e = rect(10, 5).extrude(3)\nsel = e.faces(created_by=e)\n");
    assert_eq!(m.selection("sel").unwrap().items.len(), 6);
}

// ---- pad and pocket ---------------------------------------------------------------------

#[test]
fn pad_adds_material() {
    for line in [
        "r = plate.pad(circle(8, plane=XY.offset(8)), 10)",
        "r = pad(plate, circle(8, plane=XY.offset(8)), distance=10)",
        "r = boss(plate, circle(8, plane=XY.offset(8)), 10)",
    ] {
        let m = metrics(&format!("{PLATE}{line}\n"));
        assert_close(m.volume, 14400.0 + 640.0 * PI);
        assert_bbox(&m, [-30.0, -15.0, 0.0], [30.0, 15.0, 18.0]);
    }
}

#[test]
fn pad_faces_are_selectable_by_statement_name() {
    let m = ok(&format!(
        "{PLATE}boss = plate.pad(circle(8, plane=XY.offset(8)), 10)\n\
         sel = boss.faces(created_by=boss, type=\"cylinder\")\n"
    ));
    let s = m.selection("sel").unwrap();
    assert_eq!(s.items.len(), 1);
    assert_eq!(s.items[0].kind, GeomKind::Cylinder);
    assert_close(s.items[0].radius.unwrap(), 8.0);
}

#[test]
fn blind_pocket_cuts_against_the_plane_normal() {
    let m = metrics(&format!(
        "{PLATE}r = plate.pocket(rect(10, 10, plane=XY.offset(8)), 3)\n"
    ));
    assert_close(m.volume, 14400.0 - 300.0);
    assert_bbox(&m, [-30.0, -15.0, 0.0], [30.0, 15.0, 8.0]);
    let m = metrics(&format!(
        "{PLATE}r = cut_extrude(plate, rect(10, 10, plane=XY.offset(8)), depth=3)\n"
    ));
    assert_close(m.volume, 14400.0 - 300.0);
}

#[test]
fn through_all_pocket() {
    let m = metrics(&format!(
        "{PLATE}r = plate.pocket(circle(4, plane=XY.offset(8)), through=true)\n"
    ));
    assert_close(m.volume, 14400.0 - 128.0 * PI);
    // From a plane far above the part.
    let m = metrics(&format!(
        "{PLATE}r = plate.pocket(circle(4, plane=XY.offset(100)), through=true)\n"
    ));
    assert_close(m.volume, 14400.0 - 128.0 * PI);
}

#[test]
fn symmetric_through_pocket_cuts_both_sides() {
    let m = metrics(&format!(
        "{PLATE}r = plate.pocket(circle(4, plane=XY.offset(-5)), through=true, symmetric=true)\n"
    ));
    assert_close(m.volume, 14400.0 - 128.0 * PI);
}

#[test]
fn symmetric_blind_pocket() {
    // Plane at z = 4 inside the plate, 4 deep in total: z ∈ [2, 6].
    let m = metrics(&format!(
        "{PLATE}r = plate.pocket(rect(10, 10, plane=XY.offset(4)), 4, symmetric=true)\n"
    ));
    assert_close(m.volume, 14400.0 - 400.0);
}

// ---- errors -----------------------------------------------------------------------------

#[test]
fn open_polyline_is_an_error_at_the_call() {
    let e = err("a = 1\np = polyline([[0, 0], [10, 0], [10, 5]])\n");
    assert_eq!(e.line, 2);
    assert_mentions(&e, &["open", "not closed"]);
}

#[test]
fn self_intersecting_profile_is_an_error() {
    let e = err("p = polygon([[0, 0], [10, 10], [10, 0], [0, 10]])\n");
    assert_eq!(e.line, 1);
    assert_mentions(
        &e,
        &["self-intersect", "intersects itself", "crosses itself"],
    );
}

#[test]
fn zero_area_profile_is_an_error() {
    let e = err("p = polygon([[0, 0], [5, 0], [10, 0]])\n");
    assert_mentions(&e, &["area"]);
    let e = err("p = rect(0, 5)\n");
    assert_eq!(e.line, 1);
}

#[test]
fn bad_point_lists_are_errors() {
    // An arc belongs in a polyline.
    let e = err("p = polygon([[0, 0], [10, 0], arc([5, 5], [0, 0])])\n");
    assert_mentions(&e, &["polyline"]);
    // 3D points.
    let e = err("p = polygon([[0, 0, 0], [1, 0, 0], [0, 1, 0]])\n");
    assert_mentions(&e, &["2 numbers", "[x, y]"]);
    // Too few points.
    err("p = polygon([[0, 0], [1, 0]])\n");
    // Not a list of points.
    err("p = polygon([1, 2, 3])\n");
}

#[test]
fn extrude_needs_a_profile_and_a_distance() {
    let e = err("s = extrude(box(1, 1, 1), 2)\n");
    assert_mentions(&e, &["profile"]);
    let e = err("s = rect(1, 1).extrude(0)\n");
    assert_eq!(e.line, 1);
}

#[test]
fn pocket_needs_exactly_one_of_depth_and_through() {
    let e = err(&format!(
        "{PLATE}r = plate.pocket(circle(4, plane=XY.offset(8)), 3, through=true)\n"
    ));
    assert_eq!(e.line, 2);
    let e = err(&format!(
        "{PLATE}r = plate.pocket(circle(4, plane=XY.offset(8)))\n"
    ));
    assert_eq!(e.line, 2);
    assert_mentions(&e, &["depth"]);
}

#[test]
fn through_pocket_that_misses_the_part_is_an_error() {
    // Cuts toward −Z from below the part.
    let e = err(&format!(
        "{PLATE}r = plate.pocket(circle(4, plane=XY.offset(-5)), through=true)\n"
    ));
    assert_eq!(e.line, 2);
}

#[test]
fn invalid_plane_is_an_error() {
    let e = err("pl = plane(normal=Z, x_dir=Z)\n");
    assert_mentions(&e, &["perpendicular", "parallel"]);
    err("pl = plane(normal=[0, 0, 0])\n");
}

// ---- review checks ----------------------------------------------------------------------

#[test]
fn pocket_that_removes_nothing_is_not_silently_accepted() {
    // Through pocket beside the part.
    let e = err(&format!(
        "{PLATE}r = plate.pocket(circle(4, at=[200, 0], plane=XY.offset(8)), through=true)\n"
    ));
    assert_eq!(e.line, 2);
    // Blind pocket that cuts only air above the part.
    let e = err(&format!(
        "{PLATE}r = plate.pocket(circle(4, plane=XY.offset(8)), -3)\n"
    ));
    assert_eq!(e.line, 2);
}

#[test]
fn path_that_touches_itself_is_reported_at_the_profile() {
    let e = err(
        "p = polygon([[0, 0], [10, 0], [10, 10], [0, 0], [-10, 0], [-10, -10]])\n\
         s = p.extrude(1)\n",
    );
    assert_eq!(e.line, 1, "{e}");
    assert_mentions(&e, &["touches itself", "self-intersect", "twice"]);
}

#[test]
fn circle_error_hint_is_about_the_circle() {
    let e = err("p = circle(-1)\n");
    assert!(!e.hint.contains("polyline"), "unrelated hint: {}", e.hint);
}

#[test]
fn bad_list_item_is_reported_at_the_item() {
    let e = err("p = polygon([[0, 0], [1, 0], [0, 1, 0]])\n");
    assert_eq!((e.line, e.col), (1, 30), "{e}");
    let e = err("p = polygon([[0, 0], [10, 0], arc([5, 5], [0, 0])])\n");
    assert_eq!((e.line, e.col), (1, 31), "{e}");
}
