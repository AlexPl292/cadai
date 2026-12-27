//! T287 acceptance checks: one trial that a diagnosis probe stops does not stop the probe's
//! later trials (`deadline::trial`).
//!
//! The stop is forced: `testing::inject_probe_stop_at` makes a call spin and gives it a probe
//! call limit of 50 ms, and `testing::inject_window_end_at` ends the window as a call starts.
//! So each outcome is the same on an idle and on a loaded machine. The probe's own call limit
//! (an hour here) never runs out in these checks.

use std::sync::mpsc;
use std::time::Duration;

use cad_kernel::deadline::{self, Probe, Scope};
use cad_kernel::testing::{self, HANG_GUARD};
use cad_kernel::{Kernel, OcctKernel};

const K: OcctKernel = OcctKernel;

/// Runs `f` on a new thread with the time limits held, under a window that outlasts the
/// hang guard.
fn on_thread(f: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        testing::set_limits_lifted(Some(false));
        let _scope = Scope::start(2 * HANG_GUARD);
        f();
        let _ = tx.send(());
    });
    rx.recv_timeout(HANG_GUARD)
        .expect("the checks end (a panic or a hang ends them early)");
}

/// A fillet of R1 on the 4 vertical edges of a 10 cube: it works.
fn fillet_works() -> Result<(), cad_kernel::KernelError> {
    let cube = K.make_box(10.0, 10.0, 10.0).expect("box");
    let edges: Vec<usize> = (0..K.edges(&cube).expect("edges").len()).collect();
    K.fillet(&cube, &edges[..1], 1.0, "t").map(|_| ())
}

const HOUR: Duration = Duration::from_secs(3600);

/// Base behaviour of the probe: after one stop, the next long call fails at once.
#[test]
fn without_a_trial_one_stop_stops_the_probe() {
    on_thread(|| {
        let probe = Probe::start(HOUR);
        testing::inject_probe_stop_at("fillet", 1);
        let e = fillet_works().expect_err("the hooked call is stopped");
        assert!(e.is_deadline(), "{e}");
        assert!(probe.stopped());
        let e = fillet_works().expect_err("the probe is stopped");
        assert!(e.is_deadline(), "{e}");
    });
}

/// A stop inside a trial is reported, and the probe's next call runs.
#[test]
fn a_stopped_trial_does_not_stop_the_probe() {
    on_thread(|| {
        let probe = Probe::start(HOUR);
        testing::inject_probe_stop_at("fillet", 1);
        let (out, stopped) = deadline::trial(fillet_works);
        let e = out.expect_err("the hooked call is stopped");
        assert!(e.is_deadline(), "{e}");
        assert!(stopped, "the trial reports its stop");
        assert!(!probe.stopped(), "the probe goes on");
        let (out, stopped) = deadline::trial(fillet_works);
        out.expect("the next trial runs");
        assert!(!stopped);
        fillet_works().expect("a call outside a trial runs too");
        assert!(
            deadline::take_hit().is_none(),
            "a probe stop is not the window's hit"
        );
    });
}

/// A probe stopped before the trial stays stopped: the trial's call fails at once, and it
/// is not reported as a stop of its own.
#[test]
fn a_probe_stopped_before_stays_stopped() {
    on_thread(|| {
        let probe = Probe::start(HOUR);
        testing::inject_probe_stop_at("fillet", 1);
        fillet_works().expect_err("stopped");
        let (out, stopped) = deadline::trial(fillet_works);
        assert!(out.expect_err("the probe is stopped").is_deadline());
        assert!(!stopped, "not a stop of this trial");
        assert!(probe.stopped());
    });
}

/// The end of the window inside a trial is not a trial that ran too long: the probe stays
/// stopped, and the trial does not report a stop of its own.
#[test]
fn the_end_of_the_window_stops_the_probe() {
    on_thread(|| {
        let probe = Probe::start(HOUR);
        testing::inject_window_end_at("fillet", 1);
        let (out, stopped) = deadline::trial(fillet_works);
        assert!(out.expect_err("the window ends").is_deadline());
        assert!(!stopped, "the window's end is not a slow trial");
        assert!(probe.stopped());
        let (out, _) = deadline::trial(fillet_works);
        assert!(out.expect_err("the window is spent").is_deadline());
    });
}

/// Without a probe, a trial just runs.
#[test]
fn without_a_probe_a_trial_just_runs() {
    on_thread(|| {
        let (out, stopped) = deadline::trial(fillet_works);
        out.expect("runs");
        assert!(!stopped);
    });
}
