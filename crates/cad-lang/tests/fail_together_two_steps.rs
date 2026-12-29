//! T208 acceptance checks: a fillet or chamfer whose edges fail only all together is tried in
//! two steps in the same statement (the convex edges first, or the concave edges first, then
//! the other selected edges on that result).
//!
//! Provenance:
//! - `BODY` fillet R2 (ModelMania 2023 P1 reduction): build123d, convex edges R2, then the
//!   edges of that result on the concave edges R2
//!   (`tests/oracle/fail_together_two_steps.py`, oracle/measure.py Gauss-Kronrod):
//!   91367.5179832387, valid, 1 solid. build123d's one call `fillet(body.edges(), 2)` fails.
//! - `BOTH`: `BODY` joined by a bar to the T202 yoke. Measured on the base (ec00507): the one
//!   call fails with "the edges fail only all together"; the convex edges of the selection
//!   alone fail (open chains against a wall); the concave edges alone work, and the yoke
//!   needs them first (T202), while `BODY` fails concave first (a face 0.5 wide on the ring).
//! - The box: a cube of side a with every edge rounded r is the Minkowski sum of a cube of
//!   side a − 2r and a ball r: (a−2r)³ + 6(a−2r)²r + 3π(a−2r)r² + 4/3 πr³.

use std::f64::consts::PI;
use std::sync::mpsc;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{inject_window_end_at, long_calls, set_limits_lifted, HANG_GUARD};
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, fillet_two_steps};

const BODY: &str = "ring = extrude(circle(25, plane=XZ), 30, symmetric=true)\n\
    arm = extrude(circle(15, at=[-50.5, 0]) + rect(50.5, 30).move(-50.5, -15), 15).move(0, 0, -25)\n\
    ear = extrude(circle(12.5, at=[30, 0]) + rect(30, 25).move(0, -12.5), 30).move(0, 0, -15)\n\
    body = ring + arm + ear\n";

const BODY_R2: f64 = 91367.5179832387;

const BOTH: &str = "ring = extrude(circle(25, plane=XZ), 30, symmetric=true)\n\
    arm = extrude(circle(15, at=[-50.5, 0]) + rect(50.5, 30).move(-50.5, -15), 15).move(0, 0, -25)\n\
    ear = extrude(circle(12.5, at=[30, 0]) + rect(30, 25).move(0, -12.5), 30).move(0, 0, -15)\n\
    u = extrude(rect(48, 40, center=true, plane=XZ).move(0, 0, 20) + circle(24, at=[0, 40], plane=XZ), 22, symmetric=true)\n\
    hub = u + cylinder(13, 27).move(0, 0, 40)\n\
    cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)\n\
    bar = box(70, 10, 8).move(35, -5, 2)\n\
    two = ring + arm + ear + bar + cut.move(120, 0, 0)\n\
    sel = two.edges(max_x=30) + (two.edges(created_by=hub) - two.edges(\">Z\"))\n";

/// Evaluates in a thread with a time limit.
fn metrics(src: &str) -> Metrics {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let out = match eval(&OcctKernel, &owned) {
            Ok(m) => OcctKernel
                .metrics(m.result())
                .map_err(|e| format!("metrics failed: {e}")),
            Err(e) => Err(format!("{e}")),
        };
        let _ = tx.send(out);
    });
    match rx.recv_timeout(HANG_GUARD) {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => panic!("expected success for {src:?}, got: {e}"),
        Err(_) => panic!("{src:?} did not finish in {HANG_GUARD:?}"),
    }
}

fn assert_volume(src: &str, want: f64, rel: f64) {
    let m = metrics(src);
    assert!(m.valid, "valid: {src}");
    assert_eq!(m.solids, 1, "one solid: {src}");
    assert!(
        (m.volume - want).abs() <= rel * want,
        "volume {}, expected {want}: {src}",
        m.volume
    );
}

#[test]
fn fail_together_fillet_in_one_statement() {
    assert_volume(
        &format!("{BODY}result = body.edges().fillet(2)\n"),
        BODY_R2,
        1e-6,
    );
}

/// The faces of both steps carry the statement name.
#[test]
fn both_steps_are_created_by_the_statement() {
    let src = format!("{BODY}r = body.edges().fillet(2)\nresult = r\n");
    let model = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
    let faces = OcctKernel.faces(model.result()).expect("faces");
    let own = faces
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "r"))
        .count();
    // `created_by=r` selects the faces tagged `r`. One round face per sharp selected edge at
    // least: 14 convex (first step), 5 concave (second step).
    assert!(own >= 19, "{own} faces tagged `r`");
}

/// Neither order works: the statement gives the error it gave before, after trying both.
#[test]
fn neither_order_keeps_the_fail_together_error() {
    let src = format!("{BOTH}result = sel.fillet(2)\n");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let before = fillet_two_steps();
        let out = eval(&OcctKernel, &src).map(|_| ());
        let _ = tx.send((out, fillet_two_steps() - before));
    });
    let (out, tries) = rx
        .recv_timeout(HANG_GUARD)
        .expect("the eval did not finish");
    let e = out.expect_err("no two-step order works here");
    assert!(
        e.message.contains("the edges fail only all together"),
        "{}",
        e.message
    );
    assert_eq!(tries, 2, "both orders are tried: {}", e.message);
}

/// A selection that one kernel call rounds gives the exact one-call result.
#[test]
fn one_call_fillet_is_unchanged() {
    let (a, r): (f64, f64) = (10.0, 1.0);
    let c = a - 2.0 * r;
    let want = c.powi(3) + 6.0 * c * c * r + 3.0 * PI * c * r * r + 4.0 / 3.0 * PI * r.powi(3);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let before = fillet_two_steps();
        let m = eval(
            &OcctKernel,
            "b = box(10, 10, 10)\nresult = b.edges().fillet(1)\n",
        )
        .map(|m| OcctKernel.metrics(m.result()).expect("metrics"));
        let _ = tx.send((m, fillet_two_steps() - before));
    });
    let (m, tries) = rx.recv_timeout(HANG_GUARD).expect("finish");
    let m = m.unwrap_or_else(|e| panic!("{e}"));
    assert!(m.valid);
    assert!((m.volume - want).abs() <= 1e-9 * want, "{}", m.volume);
    assert_eq!(tries, 0, "one call works: no two-step trial");
}

/// The two steps run under the kernel time window: when the window ends in the user's fillet
/// (call 1), in the first diagnosis probe (call 2) or in one of the two steps (the last two
/// calls of an eval that succeeds), that call is stopped and no further fillet runs, except
/// the one trial at a quarter of the radius after a stop in the user's fillet (T299). The
/// number of fillet calls is the one of the same eval without a window.
#[test]
fn two_steps_stay_in_the_time_window() {
    let src = format!("{BODY}result = body.edges().fillet(2)\n");
    // No limit of the diagnosis ends this eval, nor (below) a stopped one: only the window.
    set_limits_lifted(Some(true));
    let before = long_calls("fillet");
    if let Err(e) = eval(&OcctKernel, &src) {
        panic!("{e}");
    }
    let calls = long_calls("fillet") - before;
    assert!(calls >= 4, "one call, a probe and two steps: {calls} calls");
    for (nth, tries) in [(1, 0), (2, 0), (calls - 1, 1), (calls, 1)] {
        let src = src.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            set_limits_lifted(Some(true));
            let _scope = Scope::start(2 * HANG_GUARD);
            inject_window_end_at("fillet", nth as usize);
            let out = eval(&OcctKernel, &src).map(|_| ());
            let _ = tx.send((out, long_calls("fillet"), fillet_two_steps()));
        });
        let (out, ran, started) = rx
            .recv_timeout(HANG_GUARD)
            .unwrap_or_else(|_| panic!("window end in call {nth}: the eval did not return"));
        assert!(out.is_err(), "window end in call {nth}: the eval succeeds");
        let want = if nth == 1 { 2 } else { nth };
        assert_eq!(ran, want, "window end in call {nth}: fillet calls that ran");
        assert!(
            started >= tries,
            "window end in call {nth}: {started} two-step orders started"
        );
    }
}
