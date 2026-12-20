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
use std::time::{Duration, Instant};

use cad_kernel::deadline::Scope;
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
    rx.recv_timeout(Duration::from_secs(120))
        .unwrap_or_else(|_| panic!("{src:?} did not finish in 120 s"))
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

/// The probes run under the kernel time window: a short window stops the eval in time, and a
/// stopped probe gives no hint of its own.
#[test]
fn probes_stay_in_the_time_window() {
    for ms in [300, 600, 900, 1200, 1500] {
        let limit = Duration::from_millis(ms);
        let src = format!("{BASE}result = sel.chamfer(4)\n");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _scope = Scope::start(limit);
            let t = Instant::now();
            let out = eval(&OcctKernel, &src).map(|_| ());
            let _ = tx.send((out, t.elapsed()));
        });
        let (out, took) = rx
            .recv_timeout(limit + Duration::from_secs(10))
            .unwrap_or_else(|_| panic!("{ms} ms window: the eval did not return"));
        assert!(
            took < limit + Duration::from_secs(3),
            "{ms} ms window: took {took:?}"
        );
        let e = out.expect_err("the selection chamfer fails");
        if e.message.contains("did not finish") {
            assert!(!proposes_two_steps(&e), "{ms} ms window: {e}");
            assert!(!e.hint.contains(".edges().chamfer("), "{ms} ms window: {e}");
        }
    }
}
