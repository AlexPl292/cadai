//! T018 acceptance checks (language part): `revolve`, `revolution` (add), `groove` (cut).
//!
//! Provenance of expected values: analytic (cylinder volumes, Pappus' theorem
//! V = 2π · x̄ · A). XZ plane: local (u, v) = global (x, z), normal −Y.
//! - `rect(10, 5, plane=XZ)` (u ∈ [0, 10], v ∈ [0, 5]) about Z: V = 500π; 90°: 125π, bbox
//!   x ∈ [0, 10], y ∈ [0, 10] (right-hand rule about +Z); 180°: 250π, y ∈ [0, 10],
//!   x ∈ [−10, 10].
//! - `cylinder(10, 5)` + revolved square u ∈ [0, 4], v ∈ [5, 8]: 500π + 48π = 548π.
//! - `cylinder(10, 20)` − revolved square u ∈ [8, 10], v ∈ [5, 8]: 2000π − 36π·3 = 1892π.
//! - Triangle (12, 20), (9, 23), (12, 26) cut from r 12: A = 9, x̄ = 11, V = 198π.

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

const SQUARE_TOP: &str = "polygon([[0, 5], [4, 5], [4, 8], [0, 8]], plane=XZ)";
const RING: &str = "polygon([[8, 5], [10, 5], [10, 8], [8, 8]], plane=XZ)";

// ---- revolve ----------------------------------------------------------------------------

#[test]
fn full_revolve_about_z_by_default() {
    for line in [
        "s = revolve(rect(10, 5, plane=XZ))",
        "s = rect(10, 5, plane=XZ).revolve()",
        "s = revolve(rect(10, 5, plane=XZ), 360, Z, [0, 0, 0])",
        "s = revolve(profile=rect(10, 5, plane=XZ), angle=360, axis=Z, origin=[0, 0, 0])",
        "s = lathe(rect(10, 5, plane=XZ))",
    ] {
        let m = metrics(&format!("{line}\n"));
        assert!(m.valid);
        assert_close(m.volume, 500.0 * PI);
        assert_bbox(&m, [-10.0, -10.0, 0.0], [10.0, 10.0, 5.0]);
    }
}

#[test]
fn partial_angles() {
    let m = metrics("s = rect(10, 5, plane=XZ).revolve(90)\n");
    assert_close(m.volume, 125.0 * PI);
    assert_bbox(&m, [0.0, 0.0, 0.0], [10.0, 10.0, 5.0]);
    let m = metrics("s = revolve(rect(10, 5, plane=XZ), angle=180)\n");
    assert_close(m.volume, 250.0 * PI);
    assert_bbox(&m, [-10.0, 0.0, 0.0], [10.0, 10.0, 5.0]);
    let m = metrics("s = revolve(rect(10, 5, plane=XZ), -90)\n");
    assert_close(m.volume, 125.0 * PI);
    assert_bbox(&m, [0.0, -10.0, 0.0], [10.0, 0.0, 5.0]);
}

#[test]
fn axis_and_origin_are_global() {
    // Rect u ∈ [0, 10], v ∈ [2, 4] on XY about X: tube, V = π(16 − 4)·10.
    let m = metrics("s = revolve(polygon([[0, 2], [10, 2], [10, 4], [0, 4]]), axis=X)\n");
    assert_close(m.volume, 120.0 * PI);
    // About the Z axis through (20, 0, 0): radii 10..20, V = π(400 − 100)·5.
    let m = metrics("s = revolve(rect(10, 5, plane=XZ), origin=[20, 0, 0])\n");
    assert_close(m.volume, 1500.0 * PI);
}

#[test]
fn revolved_faces_carry_the_statement_name() {
    let m = ok("s = rect(10, 5, plane=XZ).revolve()\nsel = s.faces(created_by=s)\n");
    assert_eq!(m.selection("sel").unwrap().items.len(), 3);
}

// ---- revolution (add) and groove (cut) --------------------------------------------------

#[test]
fn revolution_adds_material() {
    for line in [
        format!("r = base.revolution({SQUARE_TOP})"),
        format!("r = revolution(base, {SQUARE_TOP}, 360)"),
        format!("r = revolve_add(base, profile={SQUARE_TOP})"),
    ] {
        let m = metrics(&format!("base = cylinder(10, 5)\n{line}\n"));
        assert_close(m.volume, 548.0 * PI);
        assert_bbox(&m, [-10.0, -10.0, 0.0], [10.0, 10.0, 8.0]);
    }
}

#[test]
fn groove_removes_material() {
    for line in [
        format!("r = shaft.groove({RING})"),
        format!("r = groove(shaft, {RING}, angle=360)"),
        format!("r = revolve_cut(shaft, {RING})"),
    ] {
        let m = metrics(&format!("shaft = cylinder(10, 20)\n{line}\n"));
        assert_close(m.volume, 1892.0 * PI);
    }
}

#[test]
fn v_groove_partly_outside_the_part() {
    // The triangle reaches to r = 13 (air); only the part inside r = 12 is removed.
    let m = metrics(
        "shaft = cylinder(12, 40)\n\
         r = shaft.groove(polygon([[13, 19], [9, 23], [13, 27]], plane=XZ))\n",
    );
    assert_close(m.volume, 12.0 * 12.0 * 40.0 * PI - 198.0 * PI);
}

#[test]
fn partial_groove() {
    // Half of the ring groove: removes 18π·3 = 54π.
    let m = metrics(&format!(
        "shaft = cylinder(10, 20)\nr = shaft.groove({RING}, 180)\n"
    ));
    assert_close(m.volume, 2000.0 * PI - 54.0 * PI);
}

#[test]
fn groove_faces_carry_the_statement_name() {
    let m = ok(&format!(
        "shaft = cylinder(10, 20)\ng = shaft.groove({RING})\n\
         sel = g.faces(created_by=g, type=\"plane\")\n"
    ));
    // The two annular groove walls z = 5 and z = 8.
    assert_eq!(m.selection("sel").unwrap().items.len(), 2);
}

#[test]
fn groove_that_removes_nothing_is_an_error() {
    let e = err(&format!(
        "shaft = cylinder(5, 20)\nr = shaft.groove({RING})\n"
    ));
    assert_mentions(&e, &["nothing"]);
    assert_eq!(e.line, 2);
}

// ---- errors -----------------------------------------------------------------------------

#[test]
fn profile_crossing_the_axis_is_a_clear_error() {
    let e = err("s = revolve(rect(10, 5, plane=XZ, center=true))\n");
    assert_mentions(&e, &["cross"]);
    assert_mentions(&e, &["axis"]);
    assert_eq!(e.line, 1);
    let e = err("shaft = cylinder(10, 20)\nr = shaft.groove(circle(3, at=[1, 10], plane=XZ))\n");
    assert_mentions(&e, &["cross"]);
    assert_eq!(e.line, 2);
}

#[test]
fn axis_normal_to_the_profile_plane_is_an_error() {
    // A profile on XY turned about Z stays in its plane.
    let e = err("s = revolve(rect(10, 5))\n");
    assert_mentions(&e, &["plane"]);
    assert!(e.hint.contains("XZ"), "hint should point to XZ: {}", e.hint);
}

#[test]
fn bad_angles_are_errors() {
    for angle in ["0", "400", "-720"] {
        let e = err(&format!("s = revolve(rect(10, 5, plane=XZ), {angle})\n"));
        assert_mentions(&e, &["angle"]);
    }
}

#[test]
fn a_solid_is_not_a_profile() {
    let e = err("b = box(5, 5, 5)\ns = revolve(b)\n");
    assert_mentions(&e, &["profile"]);
}

#[test]
fn axis_off_an_offset_plane_names_the_distance_and_origin() {
    // Profile on XZ moved 2 along its normal (−Y): the default axis through the origin is
    // 2 away from the profile plane; `origin=[0, -2, 0]` fixes it.
    let e = err("s = revolve(rect(10, 5, plane=XZ.offset(2)))\n");
    assert!(e.message.contains(" 2 "), "message lacks the distance: {e}");
    assert!(e.hint.contains("origin"), "hint lacks `origin`: {}", e.hint);
}
