//! T157 acceptance checks (kernel part): a result whose self-intersection check stopped on
//! its time budget, or never ran (helix sweep), says so; a finished check says nothing.
//!
//! No expected value is measured: the checks assert only the flag. The test hook
//! `set_self_check_budget` forces the budget of this thread's checks; a budget of 0 s
//! stops every check at its first progress poll.

use cad_kernel::{
    set_self_check_budget, Kernel, OcctKernel, OcctShape, PathSegment, Plane, Segment,
};

const K: OcctKernel = OcctKernel;

const XY: Plane = Plane {
    origin: [0.0, 0.0, 0.0],
    x_dir: [1.0, 0.0, 0.0],
    normal: [0.0, 0.0, 1.0],
};

/// A tube of radius 2: up 10, a bend of radius 5, then 10 along +X. Sound (bend radius >
/// profile radius, legs apart).
fn elbow() -> OcctShape {
    let disk = K.make_circle_profile(&XY, [0.0, 0.0], 2.0).unwrap();
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let path = [
        PathSegment::Line([0.0, 0.0, 10.0]),
        PathSegment::Arc {
            through: [5.0 - 5.0 * s, 0.0, 10.0 + 5.0 * s],
            to: [5.0, 0.0, 15.0],
        },
        PathSegment::Line([15.0, 0.0, 15.0]),
    ];
    K.sweep(&disk, [0.0; 3], &path).expect("elbow tube sweeps")
}

fn square(z: f64, half: f64) -> OcctShape {
    let plane = Plane {
        origin: [0.0, 0.0, z],
        ..XY
    };
    let segs = [[half, -half], [half, half], [-half, half], [-half, -half]].map(Segment::Line);
    K.make_profile(&plane, [-half, -half], &segs)
        .expect("square profile")
}

fn loft() -> OcctShape {
    let (a, b, c) = (square(0.0, 10.0), square(10.0, 6.0), square(20.0, 8.0));
    K.loft(&[&a, &b, &c], false).expect("loft builds")
}

fn shelled() -> OcctShape {
    let b = K.make_box(40.0, 30.0, 20.0).unwrap();
    K.shell(&b, &[0], 2.0, "").expect("box shells")
}

fn offset() -> OcctShape {
    K.offset_profile(&square(0.0, 10.0), 2.0, true)
        .expect("square offsets")
}

/// A disk of radius 0.5 swept two turns along a helix of radius 5 and pitch 3 (turns 3
/// apart, profile 1 wide: sound).
fn coil() -> OcctShape {
    let xz = Plane {
        origin: [0.0; 3],
        x_dir: [1.0, 0.0, 0.0],
        normal: [0.0, -1.0, 0.0],
    };
    let disk = K.make_circle_profile(&xz, [5.0, 0.0], 0.5).unwrap();
    let helix = PathSegment::Helix {
        base: [0.0; 3],
        pitch: 3.0,
        height: 6.0,
        radius: 5.0,
        left_hand: false,
    };
    K.sweep(&disk, [5.0, 0.0, 0.0], &[helix])
        .expect("coil sweeps")
}

fn skipped(s: &OcctShape) -> bool {
    K.self_check_skipped(s)
}

#[test]
fn finished_checks_leave_no_flag() {
    set_self_check_budget(None);
    assert!(!skipped(&elbow()), "sweep");
    assert!(!skipped(&loft()), "loft");
    assert!(!skipped(&shelled()), "shell");
    assert!(!skipped(&offset()), "offset2d");
}

#[test]
fn checks_stopped_by_the_budget_flag_the_result() {
    set_self_check_budget(Some(0.0));
    let flags = [
        ("sweep", skipped(&elbow())),
        ("loft", skipped(&loft())),
        ("shell", skipped(&shelled())),
        ("offset2d", skipped(&offset())),
    ];
    set_self_check_budget(None);
    for (op, flag) in flags {
        assert!(
            flag,
            "{op}: a check stopped on its budget must flag the result"
        );
    }
}

#[test]
fn budget_override_is_per_thread() {
    set_self_check_budget(Some(0.0));
    let other = std::thread::spawn(|| skipped(&elbow())).join().unwrap();
    set_self_check_budget(None);
    assert!(!other, "another thread keeps the default budget");
}

#[test]
fn helix_sweep_is_flagged_as_unchecked() {
    set_self_check_budget(None);
    assert!(skipped(&coil()));
}

#[test]
fn plain_shapes_carry_no_flag() {
    assert!(!skipped(&K.make_box(1.0, 2.0, 3.0).unwrap()));
}
