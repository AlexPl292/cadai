//! T017 acceptance checks (kernel part): planar profiles and extrude.
//!
//! Provenance of expected values: analytic.
//! - Rectangle 10 × 5 extruded 3: V = 150, 6 planar faces.
//! - Same rectangle on XZ (local y = +Z, normal −Y) extruded 4 along the normal: occupies
//!   x ∈ [0, 10], y ∈ [−4, 0], z ∈ [0, 5]; V = 200.
//! - Half disk r = 5 (line from (−5, 0) to (5, 0), arc through (0, 5) back): area 25π/2;
//!   extruded 2: V = 25π; faces: 2 caps + 1 flat side + 1 cylinder.
//! - Disk r = 3 at local (1, 2) on the plane x = 5 (x_dir = +Y, normal +X, local y = +Z),
//!   extruded 2 along +X: V = 18π; bbox x ∈ [5, 7], y ∈ [−2, 4], z ∈ [−1, 5].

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

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1.0)
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= 1e-6)
}

fn lines(points: &[[f64; 2]]) -> Vec<Segment> {
    points.iter().map(|&p| Segment::Line(p)).collect()
}

fn rect_10x5(plane: &Plane) -> OcctShape {
    K.make_profile(
        plane,
        [0.0, 0.0],
        &lines(&[[10.0, 0.0], [10.0, 5.0], [0.0, 5.0], [0.0, 0.0]]),
    )
    .expect("rectangle profile")
}

fn profile_err(plane: &Plane, start: [f64; 2], segs: &[Segment]) -> KernelError {
    match K.make_profile(plane, start, segs) {
        Ok(_) => panic!("expected an error for {start:?} {segs:?}"),
        Err(e) => e,
    }
}

#[test]
fn rectangle_extrudes_to_a_box() {
    let p = rect_10x5(&XY);
    let s = K.extrude(&p, [0.0, 0.0, 3.0]).unwrap();
    let m = K.metrics(&s).unwrap();
    assert!(m.valid);
    assert!(close(m.volume, 150.0), "volume {}", m.volume);
    assert_eq!(m.solids, 1);
    assert_eq!(m.faces, 6);
    assert_eq!(m.face_types.plane, 6);
    assert!(near(m.bbox.min, [0.0, 0.0, 0.0]) && near(m.bbox.max, [10.0, 5.0, 3.0]));
}

#[test]
fn xz_plane_maps_local_y_to_z() {
    let p = rect_10x5(&XZ);
    let s = K.extrude(&p, [0.0, -4.0, 0.0]).unwrap();
    let m = K.metrics(&s).unwrap();
    assert!(close(m.volume, 200.0), "volume {}", m.volume);
    assert!(
        near(m.bbox.min, [0.0, -4.0, 0.0]) && near(m.bbox.max, [10.0, 0.0, 5.0]),
        "bbox {:?}",
        m.bbox
    );
}

#[test]
fn arc_segment_makes_a_half_disk() {
    let p = K
        .make_profile(
            &XY,
            [-5.0, 0.0],
            &[
                Segment::Line([5.0, 0.0]),
                Segment::Arc {
                    through: [0.0, 5.0],
                    to: [-5.0, 0.0],
                },
            ],
        )
        .unwrap();
    let m = K.metrics(&K.extrude(&p, [0.0, 0.0, 2.0]).unwrap()).unwrap();
    assert!(close(m.volume, 25.0 * PI), "volume {}", m.volume);
    assert_eq!(m.faces, 4);
    assert_eq!(m.face_types.cylinder, 1);
    assert_eq!(m.face_types.plane, 3);
}

#[test]
fn circle_profile_on_an_offset_side_plane() {
    let plane = Plane {
        origin: [5.0, 0.0, 0.0],
        x_dir: [0.0, 1.0, 0.0],
        normal: [1.0, 0.0, 0.0],
    };
    let p = K.make_circle_profile(&plane, [1.0, 2.0], 3.0).unwrap();
    let m = K.metrics(&K.extrude(&p, [2.0, 0.0, 0.0]).unwrap()).unwrap();
    assert!(close(m.volume, 18.0 * PI), "volume {}", m.volume);
    assert_eq!(m.faces, 3);
    assert!(
        near(m.bbox.min, [5.0, -2.0, -1.0]) && near(m.bbox.max, [7.0, 4.0, 5.0]),
        "bbox {:?}",
        m.bbox
    );
}

#[test]
fn clockwise_path_gives_the_same_solid() {
    let p = K
        .make_profile(
            &XY,
            [0.0, 0.0],
            &lines(&[[0.0, 5.0], [10.0, 5.0], [10.0, 0.0], [0.0, 0.0]]),
        )
        .unwrap();
    let m = K.metrics(&K.extrude(&p, [0.0, 0.0, 3.0]).unwrap()).unwrap();
    assert!(m.valid);
    assert!(close(m.volume, 150.0), "volume {}", m.volume);
}

#[test]
fn open_path_is_an_error() {
    let e = profile_err(
        &XY,
        [0.0, 0.0],
        &lines(&[[10.0, 0.0], [10.0, 5.0], [0.0, 5.0]]),
    );
    assert!(e.message.contains("open"), "{e}");
}

#[test]
fn self_intersecting_path_is_an_error() {
    let e = profile_err(
        &XY,
        [0.0, 0.0],
        &lines(&[[10.0, 10.0], [10.0, 0.0], [0.0, 10.0], [0.0, 0.0]]),
    );
    assert!(
        e.message.contains("self-intersect") || e.message.contains("crosses itself"),
        "{e}"
    );
}

#[test]
fn zero_area_path_is_an_error() {
    let e = profile_err(
        &XY,
        [0.0, 0.0],
        &lines(&[[5.0, 0.0], [10.0, 0.0], [0.0, 0.0]]),
    );
    assert!(e.message.contains("area"), "{e}");
}

#[test]
fn degenerate_pieces_are_errors() {
    // Repeated point: zero-length line.
    let e = profile_err(
        &XY,
        [0.0, 0.0],
        &lines(&[[10.0, 0.0], [10.0, 0.0], [10.0, 5.0], [0.0, 0.0]]),
    );
    assert!(
        e.message.contains("same point") || e.message.contains("zero length"),
        "{e}"
    );
    // Arc through collinear points.
    let e = profile_err(
        &XY,
        [0.0, 0.0],
        &[
            Segment::Line([10.0, 0.0]),
            Segment::Arc {
                through: [5.0, 5.0],
                to: [0.0, 10.0],
            },
            Segment::Line([0.0, 0.0]),
        ],
    );
    assert!(e.message.contains("line"), "{e}");
    // Non-finite coordinate.
    let e = profile_err(&XY, [0.0, f64::NAN], &lines(&[[1.0, 0.0], [0.0, 0.0]]));
    assert!(e.message.contains("finite"), "{e}");
    // Empty path.
    let e = profile_err(&XY, [0.0, 0.0], &[]);
    assert!(!e.message.is_empty());
}

#[test]
fn invalid_circle_and_plane_are_errors() {
    assert!(K.make_circle_profile(&XY, [0.0, 0.0], 0.0).is_err());
    assert!(K.make_circle_profile(&XY, [0.0, 0.0], -1.0).is_err());
    let bad = Plane {
        origin: [0.0; 3],
        x_dir: [0.0, 0.0, 1.0],
        normal: [0.0, 0.0, 1.0],
    };
    let e = K
        .make_circle_profile(&bad, [0.0, 0.0], 1.0)
        .err()
        .expect("error");
    assert!(e.message.contains("perpendicular"), "{e}");
}

#[test]
fn extrude_rejects_zero_vectors_and_non_profiles() {
    let p = rect_10x5(&XY);
    assert!(K.extrude(&p, [0.0, 0.0, 0.0]).is_err());
    assert!(K.extrude(&p, [0.0, 0.0, f64::INFINITY]).is_err());
    // Extruding in the profile's own plane gives no volume.
    assert!(K.extrude(&p, [1.0, 0.0, 0.0]).is_err());
    // A solid is not a profile.
    let b = K.make_box(1.0, 1.0, 1.0).unwrap();
    let e = K.extrude(&b, [0.0, 0.0, 1.0]).err().expect("error");
    assert!(e.message.contains("profile"), "{e}");
}
