//! T018 acceptance checks (kernel part): revolve a planar profile about an axis.
//!
//! Provenance of expected values: analytic (cylinder/tube volumes, Pappus' theorem
//! V = 2π · x̄ · A for a profile of area A whose centroid is x̄ from the axis).
//! XZ plane (build123d): local (u, v) = global (x, z), normal −Y.
//! - Rect u ∈ [0, 10], v ∈ [0, 5] about Z: cylinder r 10, h 5, V = 500π; faces 1 cyl + 2 planes.
//! - Rect u ∈ [5, 10], v ∈ [0, 5] about Z: tube, V = π(100 − 25)·5 = 375π; faces 2 cyl + 2 planes.
//!   90°: V = 375π/4; turning +X about +Z (right-hand rule) sweeps toward +Y, so the bbox is
//!   x ∈ [0, 10], y ∈ [0, 10], z ∈ [0, 5]; faces 2 cyl + 2 caps + 2 end planes = 6.
//!   −90°: y ∈ [−10, 0].
//! - Disk r 2 centred at u = 10 about Z: torus, V = 2π²·10·2² = 80π²; 1 face.
//! - Triangle (0, 5), (5, 0), (5, 10) about Z (one vertex on the axis): A = 25, x̄ = 10/3,
//!   V = 500π/3.
//! - Same 10 × 5 rect about the axis through (20, 0, 0) along Z: radii 10..20, V = 1500π.
//! - Rect on XY, u ∈ [0, 10], v ∈ [2, 4], about X: tube along X, V = π(16 − 4)·10 = 120π.

use std::f64::consts::PI;

use cad_kernel::{Kernel, KernelError, OcctKernel, OcctShape, Plane, Segment};

const K: OcctKernel = OcctKernel;

const XY: Plane = Plane {
    origin: [0.0, 0.0, 0.0],
    x_dir: [1.0, 0.0, 0.0],
    normal: [0.0, 0.0, 1.0],
};

const XZ: Plane = Plane {
    origin: [0.0, 0.0, 0.0],
    x_dir: [1.0, 0.0, 0.0],
    normal: [0.0, -1.0, 0.0],
};

const O: [f64; 3] = [0.0, 0.0, 0.0];
const X: [f64; 3] = [1.0, 0.0, 0.0];
const Z: [f64; 3] = [0.0, 0.0, 1.0];

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1.0)
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= 1e-6)
}

fn poly(plane: &Plane, points: &[[f64; 2]]) -> OcctShape {
    let segs: Vec<Segment> = points[1..]
        .iter()
        .chain(std::iter::once(&points[0]))
        .map(|&p| Segment::Line(p))
        .collect();
    K.make_profile(plane, points[0], &segs).expect("profile")
}

fn rect(plane: &Plane, u0: f64, u1: f64, v0: f64, v1: f64) -> OcctShape {
    poly(plane, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
}

fn revolve_err(profile: &OcctShape, origin: [f64; 3], axis: [f64; 3], angle: f64) -> KernelError {
    match K.revolve(profile, origin, axis, angle) {
        Ok(_) => panic!("expected an error for axis {axis:?} through {origin:?}, angle {angle}"),
        Err(e) => e,
    }
}

fn assert_mentions(e: &KernelError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    assert!(
        words.iter().any(|w| text.contains(w)),
        "error {text:?} mentions none of {words:?}"
    );
}

#[test]
fn rectangle_on_the_axis_makes_a_cylinder() {
    let s = K
        .revolve(&rect(&XZ, 0.0, 10.0, 0.0, 5.0), O, Z, 360.0)
        .unwrap();
    let m = K.metrics(&s).unwrap();
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert!(close(m.volume, 500.0 * PI), "volume {}", m.volume);
    assert_eq!(m.faces, 3);
    assert_eq!(m.face_types.cylinder, 1);
    assert_eq!(m.face_types.plane, 2);
    assert!(
        near(m.bbox.min, [-10.0, -10.0, 0.0]) && near(m.bbox.max, [10.0, 10.0, 5.0]),
        "bbox {:?}",
        m.bbox
    );
}

#[test]
fn offset_rectangle_makes_a_tube() {
    let s = K
        .revolve(&rect(&XZ, 5.0, 10.0, 0.0, 5.0), O, Z, 360.0)
        .unwrap();
    let m = K.metrics(&s).unwrap();
    assert!(close(m.volume, 375.0 * PI), "volume {}", m.volume);
    assert_eq!(m.faces, 4);
    assert_eq!(m.face_types.cylinder, 2);
}

#[test]
fn partial_angle_follows_the_right_hand_rule() {
    let p = rect(&XZ, 5.0, 10.0, 0.0, 5.0);
    let m = K.metrics(&K.revolve(&p, O, Z, 90.0).unwrap()).unwrap();
    assert!(m.valid);
    assert!(close(m.volume, 375.0 * PI / 4.0), "volume {}", m.volume);
    assert_eq!(m.faces, 6);
    assert!(
        near(m.bbox.min, [0.0, 0.0, 0.0]) && near(m.bbox.max, [10.0, 10.0, 5.0]),
        "bbox {:?}",
        m.bbox
    );

    let m = K.metrics(&K.revolve(&p, O, Z, -90.0).unwrap()).unwrap();
    assert!(close(m.volume, 375.0 * PI / 4.0), "volume {}", m.volume);
    assert!(
        near(m.bbox.min, [0.0, -10.0, 0.0]) && near(m.bbox.max, [10.0, 0.0, 5.0]),
        "bbox {:?}",
        m.bbox
    );
}

#[test]
fn disk_makes_a_torus() {
    let p = K.make_circle_profile(&XZ, [10.0, 0.0], 2.0).unwrap();
    let m = K.metrics(&K.revolve(&p, O, Z, 360.0).unwrap()).unwrap();
    assert!(m.valid);
    assert!(close(m.volume, 80.0 * PI * PI), "volume {}", m.volume);
    assert_eq!(m.faces, 1);
    assert_eq!(m.face_types.torus, 1);
}

#[test]
fn profile_touching_the_axis_at_a_vertex_is_valid() {
    let p = poly(&XZ, &[[0.0, 5.0], [5.0, 0.0], [5.0, 10.0]]);
    let m = K.metrics(&K.revolve(&p, O, Z, 360.0).unwrap()).unwrap();
    assert!(m.valid);
    assert!(close(m.volume, 500.0 * PI / 3.0), "volume {}", m.volume);
}

#[test]
fn axis_through_another_point() {
    let p = rect(&XZ, 0.0, 10.0, 0.0, 5.0);
    let m = K
        .metrics(&K.revolve(&p, [20.0, 0.0, 0.0], Z, 360.0).unwrap())
        .unwrap();
    assert!(close(m.volume, 1500.0 * PI), "volume {}", m.volume);
    assert!(
        near(m.bbox.min, [0.0, -20.0, 0.0]) && near(m.bbox.max, [40.0, 20.0, 5.0]),
        "bbox {:?}",
        m.bbox
    );
}

#[test]
fn revolve_about_x() {
    let p = rect(&XY, 0.0, 10.0, 2.0, 4.0);
    let m = K.metrics(&K.revolve(&p, O, X, 360.0).unwrap()).unwrap();
    assert!(close(m.volume, 120.0 * PI), "volume {}", m.volume);
    assert!(
        near(m.bbox.min, [0.0, -4.0, -4.0]) && near(m.bbox.max, [10.0, 4.0, 4.0]),
        "bbox {:?}",
        m.bbox
    );
}

// ---- errors -----------------------------------------------------------------------------

#[test]
fn profile_crossing_the_axis_is_an_error() {
    let e = revolve_err(&rect(&XZ, -5.0, 5.0, 0.0, 5.0), O, Z, 360.0);
    assert_mentions(&e, &["cross"]);
    assert_mentions(&e, &["axis"]);
    // A disk around the axis crosses it too (arcs, not only corners).
    let disk = K.make_circle_profile(&XZ, [1.0, 0.0], 2.0).unwrap();
    let e = revolve_err(&disk, O, Z, 90.0);
    assert_mentions(&e, &["cross"]);
}

#[test]
fn arc_bulging_over_the_axis_is_an_error() {
    // All corners are at u >= 0.5, but the arc through (-1, 5) crosses the axis u = 0.
    let p = K
        .make_profile(
            &XZ,
            [1.0, 0.0],
            &[
                Segment::Line([5.0, 0.0]),
                Segment::Line([5.0, 10.0]),
                Segment::Line([1.0, 10.0]),
                Segment::Arc {
                    through: [-1.0, 5.0],
                    to: [1.0, 0.0],
                },
            ],
        )
        .unwrap();
    assert_mentions(&revolve_err(&p, O, Z, 360.0), &["cross"]);
}

#[test]
fn axis_outside_the_profile_plane_is_an_error() {
    // Axis normal to the plane: the face would turn inside its own plane.
    let e = revolve_err(&rect(&XY, 1.0, 10.0, 1.0, 5.0), O, Z, 360.0);
    assert_mentions(&e, &["plane"]);
    // Axis parallel to the plane but off it.
    let e = revolve_err(&rect(&XZ, 1.0, 10.0, 0.0, 5.0), [0.0, 3.0, 0.0], Z, 360.0);
    assert_mentions(&e, &["plane"]);
}

#[test]
fn bad_angles_are_errors() {
    let p = rect(&XZ, 5.0, 10.0, 0.0, 5.0);
    for angle in [0.0, 400.0, -361.0, f64::NAN, f64::INFINITY] {
        assert_mentions(&revolve_err(&p, O, Z, angle), &["angle"]);
    }
}

#[test]
fn zero_or_non_finite_axis_is_an_error() {
    let p = rect(&XZ, 5.0, 10.0, 0.0, 5.0);
    assert_mentions(&revolve_err(&p, O, [0.0; 3], 360.0), &["axis"]);
    assert_mentions(
        &revolve_err(&p, [f64::NAN, 0.0, 0.0], Z, 360.0),
        &["origin", "finite"],
    );
}

#[test]
fn a_solid_is_not_a_profile() {
    let b = K.make_box(5.0, 5.0, 5.0).unwrap();
    assert_mentions(&revolve_err(&b, [10.0, 0.0, 0.0], Z, 360.0), &["profile"]);
}
