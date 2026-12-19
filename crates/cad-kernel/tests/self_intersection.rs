//! T140 acceptance checks (kernel part): a sweep or loft whose result intersects itself is
//! an error that names the cause, even when `BRepCheck_Analyzer` calls the solid valid.
//!
//! Provenance (no expected value comes from cadai):
//! - Tight bend: a disk of radius 3 swept around an arc of radius 2. The inner side of the
//!   bend lies at radius 2 − 3 < 0, so the profile passes the bend centre and the swept
//!   solid folds over itself (analytic: bend radius < profile half-width).
//! - Loop: a disk of radius 2 swept along a path whose last leg runs along the first leg
//!   (both on the line x = 0, z ∈ [0, 10]), so the two legs of the tube coincide
//!   (analytic). build123d 0.14 builds the same sweep with `is_valid` true, and OCP
//!   `BRepAlgoAPI_Check(shape, True, True)` reports `BOPAlgo_SelfIntersect`.
//! - Twisted loft: an L profile at z 0 and 20 and the same L turned by 180° about Z at
//!   z 10 (smooth loft). build123d 0.14 `Solid.make_loft` of the same wires: `is_valid`
//!   true, OCP `BRepAlgoAPI_Check` reports `BOPAlgo_SelfIntersect` (T140 Research).

use cad_kernel::{Kernel, KernelError, OcctKernel, OcctShape, PathSegment, Plane, Segment};

const K: OcctKernel = OcctKernel;

const XY: Plane = Plane {
    origin: [0.0, 0.0, 0.0],
    x_dir: [1.0, 0.0, 0.0],
    normal: [0.0, 0.0, 1.0],
};

fn fails(built: Result<OcctShape, KernelError>, what: &str) -> KernelError {
    match built {
        Ok(_) => panic!("{what} must fail, but it gave a solid"),
        Err(e) => e,
    }
}

fn assert_self_intersection(e: &KernelError, op: &str) {
    assert!(
        e.op.contains(op),
        "error op {:?} does not name `{op}`",
        e.op
    );
    let text = e.message.to_lowercase();
    assert!(
        text.contains("intersects itself"),
        "error does not say the result intersects itself: {e}"
    );
}

fn l_profile(plane: &Plane) -> OcctShape {
    let pts = [
        [20.0, 0.0],
        [20.0, 4.0],
        [4.0, 4.0],
        [4.0, 12.0],
        [0.0, 12.0],
        [0.0, 0.0],
    ];
    let segs: Vec<Segment> = pts.iter().map(|&p| Segment::Line(p)).collect();
    K.make_profile(plane, [0.0, 0.0], &segs).unwrap()
}

#[test]
fn sweep_around_a_bend_tighter_than_the_profile_is_an_error() {
    let disk = K.make_circle_profile(&XY, [0.0, 0.0], 3.0).unwrap();
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let path = [
        PathSegment::Line([0.0, 0.0, 10.0]),
        PathSegment::Arc {
            through: [2.0 - 2.0 * s, 0.0, 10.0 + 2.0 * s],
            to: [2.0, 0.0, 12.0],
        },
        PathSegment::Line([12.0, 0.0, 12.0]),
    ];
    let e = fails(
        K.sweep(&disk, [0.0; 3], &path),
        "a sweep around a bend of radius 2 with a disk of radius 3",
    );
    assert_self_intersection(&e, "sweep");
}

#[test]
fn sweep_whose_path_runs_back_over_itself_is_an_error() {
    let disk = K.make_circle_profile(&XY, [0.0, 0.0], 2.0).unwrap();
    let path = [
        PathSegment::Line([0.0, 0.0, 20.0]),
        PathSegment::Arc {
            through: [5.0, 0.0, 25.0],
            to: [10.0, 0.0, 20.0],
        },
        PathSegment::Line([10.0, 0.0, 0.0]),
        PathSegment::Arc {
            through: [5.0, 0.0, -5.0],
            to: [0.0, 0.0, 0.0],
        },
        PathSegment::Line([0.0, 0.0, 10.0]),
    ];
    let e = fails(
        K.sweep(&disk, [0.0; 3], &path),
        "a tube whose last leg runs inside its first leg",
    );
    assert_self_intersection(&e, "sweep");
}

#[test]
fn loft_through_a_section_turned_by_180_degrees_is_an_error() {
    let at = |z: f64, x_dir: [f64; 3]| Plane {
        origin: [0.0, 0.0, z],
        x_dir,
        normal: [0.0, 0.0, 1.0],
    };
    let a = l_profile(&at(0.0, [1.0, 0.0, 0.0]));
    // x_dir −X with normal +Z maps (u, v) to (−u, −v): the L turned by 180° about Z.
    let b = l_profile(&at(10.0, [-1.0, 0.0, 0.0]));
    let c = l_profile(&at(20.0, [1.0, 0.0, 0.0]));
    let e = fails(
        K.loft(&[&a, &b, &c], false),
        "a loft through a section turned by 180°",
    );
    assert_self_intersection(&e, "loft");
}
