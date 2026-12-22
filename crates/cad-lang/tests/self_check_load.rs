//! T205 acceptance checks (language part): the self-intersection check of a sweep or loft
//! gives the same result when its thread waits for a CPU, as on a loaded machine.
//!
//! The test hook `cad_kernel::set_self_check_stall` makes this thread's checks sleep at
//! their first progress poll. A sleeping thread uses no CPU, as a thread that waits for a
//! CPU under load. The stall (5 s) is longer than the largest check budget (sweep and loft,
//! 4 s) and shorter than the evaluation time limit (60 s).
//!
//! Provenance (no expected value comes from cadai): the twisted loft and the loop sweep of
//! `self_intersection.rs` (T140): build123d 0.14 builds both, OCP `BRepAlgoAPI_Check`
//! reports `BOPAlgo_SelfIntersect` on both. Positions follow the parser convention: a
//! function call is at its name (col 10 after `result = `).

use cad_kernel::{set_self_check_stall, OcctKernel};
use cad_lang::{eval, LangError, Session};

const STALL_S: f64 = 5.0;

const L: &str = "[[0, 0], [20, 0], [20, 4], [4, 4], [4, 12], [0, 12]]";

/// The error of `src` with this thread's checks stalled.
fn stalled_err(src: &str) -> LangError {
    set_self_check_stall(Some(STALL_S));
    let out = eval(&OcctKernel, src);
    set_self_check_stall(None);
    match out {
        Ok(_) => panic!("expected the self-intersection error under load for {src:?}"),
        Err(e) => e,
    }
}

fn assert_self_intersection(e: &LangError, fname: &str) {
    assert_eq!((e.line, e.col), (1, 10), "{e}");
    let text = e.message.to_lowercase();
    assert!(text.contains(&format!("`{fname}`")), "{e}");
    assert!(text.contains("intersects itself"), "{e}");
}

#[test]
fn twisted_loft_is_an_error_under_load() {
    let e = stalled_err(&format!(
        "result = loft([polygon({L}), polygon({L}, plane=XY.offset(10)).rotate(180), \
         polygon({L}, plane=XY.offset(20))])\n"
    ));
    assert_self_intersection(&e, "loft");
}

#[test]
fn looping_sweep_is_an_error_under_load() {
    let e = stalled_err(
        "result = sweep(circle(2), path3d([[0, 0, 0], [0, 0, 20], arc([5, 0, 25], [10, 0, 20]), \
         [10, 0, 0], arc([5, 0, -5], [0, 0, 0]), [0, 0, 10]]))\n",
    );
    assert_self_intersection(&e, "sweep");
}

#[test]
fn sound_loft_gets_no_skip_note_under_load() {
    let src = "result = loft([rect(20, 20, center=true), \
               rect(12, 12, plane=XY.offset(10), center=true), \
               rect(16, 16, plane=XY.offset(20), center=true)])\n";
    set_self_check_stall(Some(STALL_S));
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let out = s.eval(src);
    set_self_check_stall(None);
    let obs = out.unwrap_or_else(|e| panic!("the loft must succeed: {e}"));
    assert!(
        !obs.contains("self-intersection check skipped"),
        "a finished check gives no note, under load too:\n{obs}"
    );
}
