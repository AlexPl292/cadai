//! T206 acceptance checks (language part): with the time limits lifted (the gate's switch
//! `CADAI_LIFT_TIME_LIMITS`, here the per-thread hook `set_limits_lifted`), an evaluation
//! gives the same result when its kernel calls wait for a CPU, as on a loaded machine.
//!
//! The hook `testing::inject_stall` makes chosen kernel calls sleep inside their guard; a
//! sleeping thread uses no CPU, as a thread that waits for a CPU. Each stall is longer than
//! the product limit it would trip: the probe call limit of a fillet diagnosis (5 s), the
//! radius-note search budget (2 s), the draft's own limit (8 s), the CPU budget of a loft's
//! self-intersection check (4 s).
//!
//! Provenance: no measured value. Each check compares the stalled run with the same run
//! without the stall (evaluated in the test), or asserts the outcome of `self_check_load.rs`
//! (twisted loft: build123d builds it, OCP `BRepAlgoAPI_Check` reports a self-intersection).

use std::sync::mpsc;
use std::time::Duration;

use cad_kernel::deadline::{default_limit, DEFAULT_LIMIT};
use cad_kernel::testing::{inject_stall, set_limits_lifted};
use cad_kernel::{set_self_check_burn, Kernel, OcctKernel};
use cad_lang::{eval, LangError};

/// A box whose four vertical edges cannot take a fillet of 6 (the faces are 10 wide). The
/// fillet fails at once; its diagnosis and its radius note try more fillets.
const TOO_BIG: &str = "a = box(10, 10, 10)\n\
                       r = a.fillet(a.edges(\"|Z\"), 6)\n";

/// Runs `f` on a new thread with the time limits lifted; fails after `secs` seconds.
fn lifted<T: Send + 'static>(secs: u64, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(secs))
        .unwrap_or_else(|_| panic!("did not finish in {secs} s"))
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// The error of TOO_BIG without a stall and with fillet calls `calls` stalled `secs` each.
fn too_big_plain_and_stalled(calls: std::ops::Range<usize>, secs: f64) -> (String, String) {
    lifted(300, move || {
        let plain = err(TOO_BIG).to_string();
        inject_stall("fillet", calls, secs);
        let stalled = err(TOO_BIG).to_string();
        (plain, stalled)
    })
}

#[test]
fn the_default_window_is_lifted() {
    let (on, off) = lifted(10, || {
        let on = default_limit();
        set_limits_lifted(Some(false));
        (on, default_limit())
    });
    assert!(on >= Duration::from_secs(1_000_000), "lifted window {on:?}");
    assert_eq!(off, DEFAULT_LIMIT);
}

/// Call 1 is the user's fillet, call 2 the first diagnosis trial.
#[test]
fn a_stalled_diagnosis_trial_gives_the_same_error() {
    let (plain, stalled) = too_big_plain_and_stalled(2..3, 6.0);
    assert_eq!(stalled, plain);
}

/// Every trial after the user's fillet stalls 0.6 s: the radius-note search (2 s, about 7
/// trials here) sees several of them.
#[test]
fn stalled_note_trials_give_the_same_error() {
    let (plain, stalled) = too_big_plain_and_stalled(2..1000, 0.6);
    assert!(plain.contains("R≈"), "the error has a radius note: {plain}");
    assert_eq!(stalled, plain);
}

#[test]
fn a_stalled_draft_gives_the_same_solid() {
    let src = "b = box(20, 20, 20)\n\
               result = b.draft(b.faces(\"+X\"), 3, XY)\n";
    let (plain, stalled) = lifted(60, move || {
        let volume = || {
            let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{e}"));
            OcctKernel.metrics(m.result()).expect("metrics").volume
        };
        let plain = volume();
        inject_stall("draft", 1..2, 9.0);
        (plain, volume())
    });
    assert_eq!(stalled, plain);
}

/// The loft's check spins 5 s of CPU time before it works: more than its 4 s budget.
#[test]
fn a_slow_loft_check_still_rejects_the_twisted_loft() {
    let l = "[[0, 0], [20, 0], [20, 4], [4, 4], [4, 12], [0, 12]]";
    let src = format!(
        "result = loft([polygon({l}), polygon({l}, plane=XY.offset(10)).rotate(180), \
         polygon({l}, plane=XY.offset(20))])\n"
    );
    let e = lifted(120, move || {
        set_self_check_burn(Some(5.0));
        let out = eval(&OcctKernel, &src);
        set_self_check_burn(None);
        out.map(|_| ())
    })
    .expect_err("the twisted loft is an error");
    assert!(e.message.contains("intersects itself"), "{e}");
}
