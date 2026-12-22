//! T205 acceptance checks (kernel part): a self-intersection check whose thread waits for a
//! CPU (a loaded machine) finishes as on an idle machine, so its result carries no
//! `self_check_skipped` flag.
//!
//! The test hook `set_self_check_stall` makes this thread's checks sleep at their first
//! progress poll; a sleeping thread uses no CPU, as a thread that waits for a CPU. The
//! stall (5 s) is longer than every check budget (sweep/loft 4 s, shell/offset2d 0.5 s).
//! No expected value is measured: the checks assert only the flag. Each op runs in its own
//! test, so the stalls run in parallel.

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{set_self_check_stall, Kernel, OcctKernel, OcctShape, Plane, Segment};

const K: OcctKernel = OcctKernel;
const STALL_S: f64 = 5.0;

const XY: Plane = Plane {
    origin: [0.0, 0.0, 0.0],
    x_dir: [1.0, 0.0, 0.0],
    normal: [0.0, 0.0, 1.0],
};

fn square(z: f64, half: f64) -> OcctShape {
    let plane = Plane {
        origin: [0.0, 0.0, z],
        ..XY
    };
    let segs = [[half, -half], [half, half], [-half, half], [-half, -half]].map(Segment::Line);
    K.make_profile(&plane, [-half, -half], &segs)
        .expect("square profile")
}

/// `self_check_skipped` of the shape `build` makes with this thread's checks stalled.
fn skipped_under_load(build: impl FnOnce() -> OcctShape) -> bool {
    set_self_check_stall(Some(STALL_S));
    let shape = build();
    set_self_check_stall(None);
    K.self_check_skipped(&shape)
}

#[test]
fn loft_check_finishes_under_load() {
    let skipped = skipped_under_load(|| {
        let (a, b, c) = (square(0.0, 10.0), square(10.0, 6.0), square(20.0, 8.0));
        K.loft(&[&a, &b, &c], false).expect("loft builds")
    });
    assert!(!skipped, "a stalled loft check must still finish");
}

#[test]
fn shell_check_finishes_under_load() {
    let skipped = skipped_under_load(|| {
        let b = K.make_box(40.0, 30.0, 20.0).unwrap();
        K.shell(&b, &[0], 2.0, "").expect("box shells")
    });
    assert!(!skipped, "a stalled shell check must still finish");
}

#[test]
fn offset_check_finishes_under_load() {
    let skipped = skipped_under_load(|| {
        K.offset_profile(&square(0.0, 10.0), 2.0, true)
            .expect("square offsets")
    });
    assert!(!skipped, "a stalled offset2d check must still finish");
}

#[test]
fn stall_is_per_thread() {
    // Longer than the hang guard: a check of the other thread that stalls does not return.
    set_self_check_stall(Some(2.0 * HANG_GUARD.as_secs_f64()));
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let b = K.make_box(40.0, 30.0, 20.0).unwrap();
        let s = K.shell(&b, &[0], 2.0, "").expect("box shells");
        let _ = tx.send(K.self_check_skipped(&s));
    });
    let other_skipped = rx.recv_timeout(HANG_GUARD);
    set_self_check_stall(None);
    let other_skipped = other_skipped.expect("another thread's check must not stall");
    assert!(!other_skipped);
}
