//! T020 acceptance checks: a selected planar face as a sketch plane.
//!
//! Provenance of expected values: analytic.
//! - Face plane convention (CadQuery `Workplane.workplane()` defaults, `centerOption=
//!   "ProjectedOrigin"`): normal n = outward face normal; origin = the global origin projected
//!   onto the face plane; x_dir = Z × n, or +X when n is ±Z; local y = n × x_dir (as every
//!   plane in cadai). Worked out for the faces of `box(40, 30, 10)`:
//!   - `>Z` (z = 10): origin (0, 0, 10), x = +X, y = +Y.
//!   - `<Z` (z = 0): origin (0, 0, 0), x = +X, y = −Z × X = −Y.
//!   - `>X` (x = 40): origin (40, 0, 0), x = Z × X = +Y, y = X × Y = +Z.
//!   - `<X` (x = 0): origin (0, 0, 0), x = Z × −X = −Y, y = −X × −Y = +Z.
//!   - `>Y` (y = 30): origin (0, 30, 0), x = Z × Y = −X, y = Y × −X = +Z.
//!   - `<Y` (y = 0): origin (0, 0, 0), x = Z × −Y = +X, y = −Y × X = +Z.
//! - A disk r = 1 at local [5, 3] extruded 2 has its centre at origin + 5·x + 3·y and spans
//!   ±1 across, 0..2 along n.
//! - Volumes: box 40·30·10 = 12000; pad/pocket of a 10 × 10 square, 5 / 4 deep: ±500 / −400.

use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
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

fn assert_mentions_all(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    for w in words {
        assert!(text.contains(w), "error {text:?} does not mention {w:?}");
    }
}

const BOX: &str = "b = box(40, 30, 10)\n";

/// Bbox of a disk r = 1 at local [5, 3] on `plane`, extruded 2.
fn disk_on(plane: &str) -> Metrics {
    metrics(&format!(
        "{BOX}s = circle(1, at=[5, 3], plane={plane}).extrude(2)\n"
    ))
}

// ---- conversion: origin, normal, x axis ---------------------------------------------------

#[test]
fn top_face_plane() {
    let m = disk_on("b.face(\">Z\")");
    assert_bbox(&m, [4.0, 2.0, 10.0], [6.0, 4.0, 12.0]);
}

#[test]
fn bottom_face_plane_points_down_with_local_y_minus_y() {
    let m = disk_on("b.face(\"<Z\")");
    assert_bbox(&m, [4.0, -4.0, -2.0], [6.0, -2.0, 0.0]);
}

#[test]
fn side_face_planes_have_local_y_up() {
    // >X: centre (40, 5, 3), extruded to +X.
    assert_bbox(
        &disk_on("b.face(\">X\")"),
        [40.0, 4.0, 2.0],
        [42.0, 6.0, 4.0],
    );
    // <X: centre (0, -5, 3), extruded to -X.
    assert_bbox(
        &disk_on("b.face(\"<X\")"),
        [-2.0, -6.0, 2.0],
        [0.0, -4.0, 4.0],
    );
    // >Y: centre (-5, 30, 3), extruded to +Y.
    assert_bbox(
        &disk_on("b.face(\">Y\")"),
        [-6.0, 30.0, 2.0],
        [-4.0, 32.0, 4.0],
    );
    // <Y: centre (5, 0, 3), extruded to -Y.
    assert_bbox(
        &disk_on("b.face(\"<Y\")"),
        [4.0, -2.0, 2.0],
        [6.0, 0.0, 4.0],
    );
}

#[test]
fn origin_is_the_global_origin_projected_onto_the_face() {
    // Top face of the moved box is at z = 30; local [25, 25] is global (25, 25, 30).
    let m = metrics(
        "c = box(10, 10, 10).move(20, 20, 20)\n\
         s = circle(1, at=[25, 25], plane=c.face(\">Z\")).extrude(2)\n",
    );
    assert_bbox(&m, [24.0, 24.0, 30.0], [26.0, 26.0, 32.0]);
}

#[test]
fn plane_method_plane_function_and_offset_accept_a_face() {
    for plane in [
        "b.face(\">Z\").plane()",
        "plane(b.face(\">Z\"))",
        "b.faces(\">Z\").plane()",
        "b.faces(\">Z\")",
    ] {
        let m = disk_on(plane);
        assert_bbox(&m, [4.0, 2.0, 10.0], [6.0, 4.0, 12.0]);
    }
    let m = disk_on("b.face(\">Z\").offset(3)");
    assert_bbox(&m, [4.0, 2.0, 13.0], [6.0, 4.0, 15.0]);
    let m = disk_on("offset(b.face(\">X\"), 1)");
    assert_bbox(&m, [41.0, 4.0, 2.0], [43.0, 6.0, 4.0]);
}

#[test]
fn x_dir_overrides_the_local_x_axis() {
    // x = +Y, local y = Z × Y = -X: local [5, 3] is global (-3, 5, 10).
    let m = disk_on("b.face(\">Z\").plane(x_dir=Y)");
    assert_bbox(&m, [-4.0, 4.0, 10.0], [-2.0, 6.0, 12.0]);
}

#[test]
fn a_face_plane_is_the_same_for_every_profile_kind() {
    let m = metrics(&format!(
        "{BOX}s = rect(4, 2, plane=b.face(\">X\")).extrude(1)\n"
    ));
    assert_bbox(&m, [40.0, 0.0, 0.0], [41.0, 4.0, 2.0]);
    let m = metrics(&format!(
        "{BOX}s = polygon([[0, 0], [4, 0], [0, 2]], plane=b.face(\">X\")).extrude(1)\n"
    ));
    assert_close(m.volume, 4.0);
    assert_bbox(&m, [40.0, 0.0, 0.0], [41.0, 4.0, 2.0]);
}

// ---- pad and pocket on a face ---------------------------------------------------------------

#[test]
fn pad_on_a_face_grows_out_of_the_part() {
    let m = metrics(&format!(
        "{BOX}r = b.pad(rect(10, 10, plane=b.face(\">Z\")), 5)\n"
    ));
    assert!(m.valid);
    assert_close(m.volume, 12500.0);
    assert_bbox(&m, [0.0, 0.0, 0.0], [40.0, 30.0, 15.0]);
    let m = metrics(&format!(
        "{BOX}r = b.pad(rect(10, 10, plane=b.face(\"<Y\")), 5)\n"
    ));
    assert_close(m.volume, 12500.0);
    assert_bbox(&m, [0.0, -5.0, 0.0], [40.0, 30.0, 10.0]);
}

#[test]
fn pocket_on_a_face_cuts_into_the_part() {
    // >X face: the square spans y 0..10, z 0..10 and is cut 4 deep to x = 36.
    let m = metrics(&format!(
        "{BOX}r = b.pocket(rect(10, 10, plane=b.face(\">X\")), 4)\n"
    ));
    assert!(m.valid);
    assert_close(m.volume, 11600.0);
    assert_bbox(&m, [0.0, 0.0, 0.0], [40.0, 30.0, 10.0]);
    // Closed pocket in the top face: 10 x 10 at (5..15, 5..15), 4 deep.
    let m = metrics(&format!(
        "{BOX}r = b.pocket(polygon([[5, 5], [15, 5], [15, 15], [5, 15]], \
         plane=b.face(\">Z\").plane()), 4)\n"
    ));
    assert_close(m.volume, 11600.0);
    assert_eq!(m.faces, 11);
    let m = metrics(&format!(
        "{BOX}r = b.pocket(circle(2, at=[10, 5], plane=b.face(\"<Y\")), through=true)\n"
    ));
    assert_close(m.volume, 12000.0 - std::f64::consts::PI * 4.0 * 30.0);
}

// ---- errors ---------------------------------------------------------------------------------

#[test]
fn more_than_one_face_is_an_error() {
    let e = err(&format!("{BOX}p = b.faces(\"|Z\").plane()\n"));
    assert_mentions_all(&e, &["exactly one", "2 faces"]);
    // At the selection: a method call sits at its method name, `faces` in column 7.
    assert_eq!((e.line, e.col), (2, 7));
    let e = err(&format!(
        "{BOX}s = rect(4, 2, plane=b.faces(\"|X\")).extrude(1)\n"
    ));
    assert_mentions_all(&e, &["exactly one", "2 faces"]);
}

#[test]
fn a_non_planar_face_is_an_error() {
    let e = err("c = cylinder(5, 10)\np = c.faces(type=\"cylinder\").plane()\n");
    assert_mentions_all(&e, &["planar", "cylinder"]);
    let e =
        err("c = cylinder(5, 10)\ns = circle(1, plane=c.faces(type=\"cylinder\")).extrude(1)\n");
    assert_mentions_all(&e, &["planar", "cylinder"]);
}

#[test]
fn edges_are_not_a_plane() {
    let e = err(&format!("{BOX}p = b.edges(\">Z\").plane()\n"));
    assert_mentions_all(&e, &["face", "edges"]);
}

#[test]
fn a_face_plane_takes_no_normal_and_a_perpendicular_x_dir() {
    let e = err(&format!("{BOX}p = b.face(\">Z\").plane(normal=X)\n"));
    assert_mentions_all(&e, &["normal", "face"]);
    let e = err(&format!("{BOX}p = b.face(\">Z\").plane(x_dir=Z)\n"));
    assert_mentions_all(&e, &["x_dir", "perpendicular"]);
}

// ---- review checks --------------------------------------------------------------------------

#[test]
fn a_positional_x_axis_after_a_face_is_named_in_the_message() {
    let e = err(&format!("{BOX}p = b.face(\">Z\").plane(Y)\n"));
    assert!(e.message.contains("x_dir="), "message {:?}", e.message);
}

#[test]
fn tilted_face_plane() {
    // 45° chamfer of the top edge at x = 40: face from (38, y, 10) to (40, y, 8),
    // n = (1, 0, 1)/√2, centre (39, 15, 9), c·n = 48/√2, origin = (24, 0, 24).
    // x = Z × n normalized = +Y; y = n × x = (−1, 0, 1)/√2.
    // rect(4, 2) corners origin + u·x + v·y, u ∈ [0, 4], v ∈ [0, 2], extruded 2 along n:
    // x ∈ [24 − √2, 24 + √2], y ∈ [0, 4], z ∈ [24, 24 + 2√2].
    let s2 = std::f64::consts::SQRT_2;
    let m = metrics(&format!(
        "{BOX}c = b.edges(\"|Y\", min_x=39, min_z=9).chamfer(2)\n\
         s = rect(4, 2, plane=c.face(created_by=c)).extrude(2)\n"
    ));
    assert_close(m.volume, 16.0);
    assert_bbox(
        &m,
        [24.0 - s2, 0.0, 24.0],
        [24.0 + s2, 4.0, 24.0 + 2.0 * s2],
    );
}
