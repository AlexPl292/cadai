//! T062 acceptance checks: `path3d`, `sweep`, `sweep_add`, `sweep_cut`.
//!
//! Provenance of expected values: analytic.
//! - A disk of area A swept along a straight path of length L: V = A·L (prism).
//! - A disk swept along a circular arc of radius R and angle θ, its centre on the arc:
//!   V = A·R·θ (Pappus). Quarter arc R 10: V = 9π · 5π = 45π².
//! - Line 15 + quarter arc R 10 (tangent join): the sum, 135π + 45π². Path from (0, 0, 0)
//!   up to (0, 0, 15), bend about the centre (10, 0, 15) to (10, 0, 25), heading +X. The
//!   bbox: x from −3 (straight leg) to 10 (end cap), y ±3, z from 0 to 15 + 10 + 3 = 28.
//! - Annulus r 3 / hole r 2 along a line of length 15: (9 − 4)π·15 = 75π.
//! - Box 20 × 20 × 20 minus a disk r 2 swept through it along a line: 8000 − 4π·20.
//!   build123d `sweep` gives the same values (probe in the T062 task Research).

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

/// Quarter bend of radius 10 from (0, 0, 15) heading +Z to (10, 0, 25) heading +X.
const BEND: &str = "arc([10 - 10 * cos(45), 0, 15 + 10 * sin(45)], [10, 0, 25])";

fn elbow() -> String {
    format!("path3d([[0, 0, 0], [0, 0, 15], {BEND}])")
}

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

// ---- sweep ------------------------------------------------------------------------------

#[test]
fn disk_along_a_straight_path() {
    for line in [
        "s = sweep(circle(3), path3d([[0, 0, 0], [0, 0, 15]]))",
        "s = circle(3).sweep(path3d([[0, 0, 0], [0, 0, 15]]))",
        "s = pipe(circle(3), [[0, 0, 0], [0, 0, 15]])",
        "s = sweep(profile=circle(3), path=spine([[0, 0, 0], [0, 0, 15]]))",
    ] {
        let m = metrics(&format!("{line}\n"));
        assert_close(m.volume, 135.0 * PI);
        assert_bbox(&m, [-3.0, -3.0, 0.0], [3.0, 3.0, 15.0]);
    }
}

#[test]
fn disk_along_a_quarter_arc() {
    // The disk lies on the path start (z = 15), so its centre follows the arc (Pappus).
    let m = metrics(&format!(
        "s = sweep(circle(3, plane=XY.offset(15)), path3d([[0, 0, 15], {BEND}]))\n"
    ));
    assert_close(m.volume, 45.0 * PI * PI);
}

#[test]
fn pipe_elbow_line_and_arc() {
    let m = metrics(&format!("s = sweep(circle(3), {})\n", elbow()));
    assert_close(m.volume, 135.0 * PI + 45.0 * PI * PI);
    assert_bbox(&m, [-3.0, -3.0, 0.0], [10.0, 3.0, 28.0]);
}

#[test]
fn path_can_be_a_named_value() {
    let m = metrics(&format!(
        "route = {}\ns = sweep(circle(3), route)\n",
        elbow()
    ));
    assert_close(m.volume, 135.0 * PI + 45.0 * PI * PI);
}

#[test]
fn annulus_keeps_its_hole() {
    let m = metrics("s = sweep(circle(3) - circle(2), path3d([[0, 0, 0], [0, 0, 15]]))\n");
    assert_close(m.volume, 75.0 * PI);
    // Outer cylinder, inner cylinder, two annular caps.
    assert_eq!(m.faces, 4);
}

#[test]
fn profile_on_a_side_plane() {
    // Disk on YZ (normal +X) swept along +X from the origin: 9π · 12.
    let m = metrics("s = sweep(circle(3, plane=YZ), path3d([[0, 0, 0], [12, 0, 0]]))\n");
    assert_close(m.volume, 108.0 * PI);
    assert_bbox(&m, [0.0, -3.0, -3.0], [12.0, 3.0, 3.0]);
}

#[test]
fn swept_faces_carry_the_statement_name() {
    let m = ok("s = sweep(circle(3), path3d([[0, 0, 0], [0, 0, 15]]))\n\
                sel = s.faces(created_by=s)\n");
    assert_eq!(m.selection("sel").unwrap().items.len(), 3);
}

// ---- sweep_add / sweep_cut --------------------------------------------------------------

#[test]
fn sweep_add_joins_the_part() {
    // Plate 20 × 20 × 5 plus a rod r 3 from its top face up 15: 2000 + 135π.
    for line in [
        "r = plate.sweep_add(circle(3, at=[10, 10], plane=XY.offset(5)), [[10, 10, 5], [10, 10, 20]])",
        "r = sweep_add(plate, circle(3, at=[10, 10], plane=XY.offset(5)), path3d([[10, 10, 5], [10, 10, 20]]))",
        "r = pipe_add(plate, circle(3, at=[10, 10], plane=XY.offset(5)), [[10, 10, 5], [10, 10, 20]])",
    ] {
        let m = metrics(&format!("plate = box(20, 20, 5)\n{line}\n"));
        assert_close(m.volume, 2000.0 + 135.0 * PI);
        assert_bbox(&m, [0.0, 0.0, 0.0], [20.0, 20.0, 20.0]);
    }
}

#[test]
fn sweep_add_new_faces_carry_the_statement_name() {
    let m = ok("plate = box(20, 20, 5)\n\
                r = plate.sweep_add(circle(3, at=[10, 10], plane=XY.offset(5)), [[10, 10, 5], [10, 10, 20]])\n\
                sel = r.faces(created_by=r, type=\"cylinder\")\n");
    assert_eq!(m.selection("sel").unwrap().items.len(), 1);
}

#[test]
fn sweep_add_that_does_not_touch_is_an_error() {
    let e = err("plate = box(20, 20, 5)\n\
                 r = plate.sweep_add(circle(3, at=[10, 10], plane=XY.offset(30)), [[10, 10, 30], [10, 10, 40]])\n");
    assert_eq!(e.line, 2, "{e}");
    assert_mentions(&e, &["touch", "share"]);
}

#[test]
fn sweep_cut_removes_material() {
    // A disk r 2 swept through a 20 cube along +Y (profile on XZ at y = 0, normal −Y,
    // path along +Y): 8000 − 4π·20.
    for line in [
        "r = cube.sweep_cut(circle(2, at=[10, 10], plane=XZ), [[10, 0, 10], [10, 20, 10]])",
        "r = sweep_cut(cube, circle(2, at=[10, 10], plane=XZ), path3d([[10, 0, 10], [10, 20, 10]]))",
        "r = pipe_cut(cube, circle(2, at=[10, 10], plane=XZ), [[10, 0, 10], [10, 20, 10]])",
    ] {
        let m = metrics(&format!("cube = box(20, 20, 20)\n{line}\n"));
        assert_close(m.volume, 8000.0 - 80.0 * PI);
    }
}

#[test]
fn sweep_cut_that_removes_nothing_is_an_error() {
    let e = err("cube = box(20, 20, 20)\n\
                 r = cube.sweep_cut(circle(2, at=[50, 50], plane=XZ), [[50, 0, 50], [50, 20, 50]])\n");
    assert_eq!(e.line, 2, "{e}");
    assert_mentions(&e, &["nothing"]);
}

// ---- negative checks --------------------------------------------------------------------

#[test]
fn profile_wider_than_the_bend_is_an_error() {
    // r 12 around a bend of radius 10 folds over itself.
    let src = format!("s = sweep(circle(12), {})\n", elbow());
    let e = err(&src);
    // At the arc item (`awk index` of "arc" gives 54).
    assert_eq!((e.line, e.col), (1, 54), "{e}");
    assert_mentions(&e, &["radius"]);
    assert!(e.message.contains("10"), "{e}");
}

#[test]
fn sharp_corner_is_an_error() {
    let src = "s = sweep(circle(3), path3d([[0, 0, 0], [0, 0, 15], [10, 0, 15]]))\n";
    let e = err(src);
    // At the corner point `[0, 0, 15]`.
    assert_eq!((e.line, e.col), (1, 41), "{e}");
    assert_mentions(&e, &["corner", "tangent"]);
    assert!(e.hint.contains("arc"), "{e}");
}

#[test]
fn arc_that_starts_off_tangent_is_an_error() {
    // The line runs +Z. The arc's circle has its centre at (0, 0, 20), right above the
    // join, so the arc starts toward +X.
    let src =
        "s = sweep(circle(3), path3d([[0, 0, 0], [0, 0, 15], arc([5, 0, 20], [0, 0, 25])]))\n";
    let e = err(src);
    assert_eq!((e.line, e.col), (1, 41), "{e}");
    assert_mentions(&e, &["corner", "tangent"]);
}

#[test]
fn open_polyline_profile_closes_itself() {
    // T193: the polyline closes with a straight side; triangle area 3·3/2 = 4.5, × 5 = 22.5.
    let m = metrics("s = sweep(polyline([[0, 0], [3, 0], [3, 3]]), [[0, 0, 0], [0, 0, 5]])\n");
    assert_close(m.volume, 22.5);
}

#[test]
fn path_with_2d_points_is_an_error() {
    let e = err("s = sweep(circle(3), path3d([[0, 0], [0, 15]]))\n");
    // At the first item `[0, 0]` (the list bracket is at 29).
    assert_eq!((e.line, e.col), (1, 30), "{e}");
    assert_mentions(&e, &["3 numbers", "[x, y, z]"]);
}

#[test]
fn path_with_one_point_is_an_error() {
    let e = err("s = sweep(circle(3), path3d([[0, 0, 0]]))\n");
    assert_mentions(&e, &["at least"]);
}

#[test]
fn path_starting_with_an_arc_is_an_error() {
    let e = err(&format!("s = sweep(circle(3), path3d([{BEND}]))\n"));
    assert_mentions(&e, &["starts with"]);
}

#[test]
fn repeated_path_point_is_an_error() {
    let e = err("s = sweep(circle(3), path3d([[0, 0, 0], [0, 0, 0], [0, 0, 5]]))\n");
    assert_eq!((e.line, e.col), (1, 41), "{e}");
    assert_mentions(&e, &["same", "repeat"]);
}

#[test]
fn straight_arc_is_an_error() {
    let e = err("s = sweep(circle(3), path3d([[0, 0, 0], arc([0, 0, 5], [0, 0, 10])]))\n");
    assert_eq!((e.line, e.col), (1, 41), "{e}");
    assert_mentions(&e, &["line", "collinear"]);
}

#[test]
fn profile_along_its_own_plane_is_an_error() {
    // The disk lies on XY and the path runs along X: the sweep has no volume.
    let e = err("s = sweep(circle(3), path3d([[0, 0, 0], [10, 0, 0]]))\n");
    assert_mentions(&e, &["plane"]);
    assert!(
        e.hint.contains("YZ") || e.hint.contains("perpendicular"),
        "{e}"
    );
}

#[test]
fn mixed_arc_points_are_an_error() {
    let e = err("s = sweep(circle(3), path3d([[0, 0, 0], arc([1, 2], [0, 0, 10])]))\n");
    assert_mentions(&e, &["3 numbers", "same"]);
}

#[test]
fn three_d_arc_in_a_polyline_is_an_error() {
    let e = err("p = polyline([[0, 0], arc([5, 5, 0], [10, 0, 0]), [0, 0]])\n");
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions(&e, &["2d", "3d"]);
}

#[test]
fn two_d_polyline_as_a_path_is_an_error() {
    // A profile (closed planar face) is not a path.
    let e = err("s = sweep(circle(3), polyline([[0, 0], [5, 0], [5, 5], [0, 0]]))\n");
    assert_mentions(&e, &["path3d"]);
}
