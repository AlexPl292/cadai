//! T175 acceptance checks: the mixed concave/convex edge feature error proposes only a fix
//! that cadai ran.
//!
//! Model: the reduced ModelMania 2003 joint (T175 issue): a sphere cut flush by the top
//! plane, joined by a slab. The selection runs from the concave sphere/slab edges into the
//! convex edges of the top plane. The fillet of these edges works since T177 (its checks:
//! `joint_fillet.rs`); the chamfer takes the same diagnosis path and still fails, so the
//! checks use `chamfer`.
//!
//! Provenance: no expected value comes from cadai's output. The checks run the statements a
//! hint names and require a valid solid (the kernel's `BRepCheck_Analyzer` verdict). The
//! fall-through case (distance 5) is chosen because both fixes fail there; the test checks
//! that precondition first.

use std::sync::mpsc;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{inject_window_end_at, long_calls, set_limits_lifted, HANG_GUARD};
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const BASE: &str = "sph = sphere(35).move(110, 50, 25) & box(80, 80, 50).move(70, 10, 0)\n\
                    slab = box(110, 40, 10).move(0, 10, 40)\n\
                    body = sph + slab\n\
                    sel = body.edges(min_x=70, min_z=1)\n";

const SPLIT: &str = "cannot change from concave to convex";

/// Evaluates in a thread with a time limit; the error text on failure.
fn run(src: &str) -> Result<Metrics, String> {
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
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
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

/// The two statements of the two-step hint, with the selection of `BASE` made again on `a`.
fn two_steps(r: &str) -> String {
    format!(
        "{BASE}a = (sel & body.edges(concave=true)).chamfer({r})\n\
         result = (a.edges(min_x=70, min_z=1) - a.edges(created_by=a) & a.edges(convex=true)).chamfer({r})\n"
    )
}

fn proposes_two_steps(e: &LangError) -> bool {
    e.hint.contains("concave=true") && e.hint.contains("convex=true")
}

#[test]
fn two_step_hint_only_when_both_steps_work() {
    let e = err(&format!("{BASE}result = sel.chamfer(4)\n"));
    if proposes_two_steps(&e) {
        let m = run(&two_steps("4"))
            .unwrap_or_else(|f| panic!("the hint proposes two steps: {e}\nthey fail: {f}"));
        assert!(m.valid, "the two steps give an invalid solid; hint: {e}");
    }
}

#[test]
fn hint_names_the_all_edges_chamfer_and_it_works() {
    let e = err(&format!("{BASE}result = sel.chamfer(4)\n"));
    let stmt = "body.edges().chamfer(4)";
    assert!(e.hint.contains(stmt), "the hint names `{stmt}`: {e}");
    let m = run(&format!("{BASE}result = {stmt}\n"))
        .unwrap_or_else(|f| panic!("`{stmt}` named by the hint fails: {f}"));
    assert!(m.valid, "`{stmt}` gives an invalid solid");
    assert_eq!(m.solids, 1);
}

#[test]
fn no_fix_is_proposed_when_neither_works() {
    // Precondition: at distance 5 both fixes fail.
    assert!(
        run(&two_steps("5")).is_err(),
        "two steps at distance 5 work"
    );
    assert!(
        run(&format!("{BASE}result = body.edges().chamfer(5)\n")).is_err(),
        "all edges at distance 5 work"
    );
    let e = err(&format!("{BASE}result = sel.chamfer(5)\n"));
    assert!(!proposes_two_steps(&e), "proposes the two steps: {e}");
    assert!(
        !e.hint.contains(".edges().chamfer("),
        "proposes the all-edges chamfer: {e}"
    );
    assert!(
        !e.message.contains(SPLIT),
        "falls through to the next diagnosis: {e}"
    );
}

/// The probes run under the kernel time window: when the window ends in the user's chamfer
/// (call 1) or in a probe (each later call), that call is stopped, no further chamfer runs
/// (except the one trial at a quarter of the distance after a stop in the user's chamfer,
/// T299), and a stopped eval gives no hint of its own. The number of chamfer calls is the one of the
/// same eval without a window.
#[test]
fn probes_stay_in_the_time_window() {
    let src = format!("{BASE}result = sel.chamfer(4)\n");
    // No limit of the diagnosis ends this eval, nor (below) a stopped one: only the window.
    set_limits_lifted(Some(true));
    let before = long_calls("chamfer");
    err(&src);
    let calls = long_calls("chamfer") - before;
    assert!(calls >= 2, "the diagnosis runs a probe: {calls} calls");
    for nth in 1..=calls {
        let src = src.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            set_limits_lifted(Some(true));
            let _scope = Scope::start(2 * HANG_GUARD);
            inject_window_end_at("chamfer", nth as usize);
            let out = eval(&OcctKernel, &src).map(|_| ());
            let _ = tx.send((out, long_calls("chamfer")));
        });
        let (out, ran) = rx
            .recv_timeout(HANG_GUARD)
            .unwrap_or_else(|_| panic!("window end in call {nth}: the eval did not return"));
        let want = if nth == 1 { 2 } else { nth };
        assert_eq!(
            ran, want,
            "window end in call {nth}: chamfer calls that ran"
        );
        let e = out.expect_err("the selection chamfer fails");
        if e.message.contains("did not finish") {
            assert!(!proposes_two_steps(&e), "window end in call {nth}: {e}");
            assert!(
                !e.hint.contains(".edges().chamfer("),
                "window end in call {nth}: {e}"
            );
        }
    }
}
