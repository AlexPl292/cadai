//! T299 acceptance checks: a `fillet` or `chamfer` stopped by the time limit tries the same
//! edges once more at a quarter of the size. When that trial also does not finish within its
//! budget, the error says that more time is unlikely to help and advises a change of the
//! construction, not `--timeout` or a smaller size. When the trial finishes, the error keeps
//! the deadline text with its `--timeout` advice.
//!
//! No check reads a clock. Every window is forced: `inject_window_end_at` ends the window as
//! the stopped call starts, and the window's limit (2 × HANG_GUARD) sets the trial budget.
//! The reproducer's quarter-size trial loops in OCCT itself (issue #299: radius 0.5 stalls with
//! `--timeout 15`; build123d loops on cadai's STEP of the part too); the chamfer trial loops by
//! the hook `inject_window_end_then_hangs`.

use std::sync::mpsc;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{self, long_calls, HANG_GUARD};
use cad_kernel::OcctKernel;
use cad_lang::{eval, LangError};

/// How a test hook stops the `nth` call of `op`.
#[derive(Clone, Copy)]
enum Stop {
    /// Call `nth` spins and the window ends as it starts; later calls run as usual.
    Once(usize),
    /// Call `nth` spins and the window ends as it starts; every later call spins too.
    FromThenOn(usize),
}

/// Evaluates `src` on a new thread under a window of 2 × HANG_GUARD that `stop` ends in
/// `op`. Returns the error and the number of `op` calls that ran.
fn stopped(src: &str, op: &'static str, stop: Stop) -> (LangError, u64) {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // The trial budget and the probe limits must stay in force under the gate's switch.
        testing::set_limits_lifted(Some(false));
        let _scope = Scope::start(2 * HANG_GUARD);
        match stop {
            Stop::Once(nth) => testing::inject_window_end_at(op, nth),
            Stop::FromThenOn(nth) => testing::inject_window_end_then_hangs(op, nth),
        }
        let out = eval(&OcctKernel, &owned).map(|_| ());
        let _ = tx.send((out, long_calls(op)));
    });
    let (out, calls) = rx
        .recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not return"));
    match out {
        Ok(()) => panic!("expected an error for {src:?}"),
        Err(e) => (e, calls),
    }
}

/// The reproducer of issue #299 (bench run 2026-12-29-1848, ModelMania 2018, reduced): the
/// junction fillet of line 9 loops in OCCT at radius 2 and at radius 0.5.
const YOKE: &str = "\
front = polyline([[-19, 0], [-23.8, 37], radius_arc([23.8, 37], -24, large=true), [19, 0]], plane=XZ)
side = polygon([[-10, 0], [10, 0], [12.3, 67], [-12.3, 67]], plane=YZ)
fork = extrude(front, 60).move(0, 30, 0) & extrude(side, 80).move(-40, 0, 0)
slot = extrude(rect(22, 42, at=[0, 19], plane=XZ) + circle(11, at=[0, 40], plane=XZ), 60).move(0, 30, 0)
hub = cylinder(13, 27).move(0, 0, 40)
body = fork + hub - slot
yoke_f = body.fillet(body.edges() - body.edges(created_by=hub), 2)
junction = yoke_f.edges(created_by=hub) & yoke_f.edges(created_by=fork)
result = yoke_f.fillet(junction, 2)
";

/// The text of an error that says the size does not matter: the deadline mark (trace cause
/// `timeout`), both sizes, no `--timeout` and no smaller size, and a change of the
/// construction in the hint.
fn assert_stalls_at_any_size(e: &LangError, op: &str, sizes: [&str; 2]) {
    let text = format!("{} {}", e.message, e.hint);
    assert!(
        e.message
            .contains(&format!("the kernel did not finish `{op}`")),
        "deadline mark (trace cause `timeout`): {e}"
    );
    assert!(!text.contains("--timeout"), "advises --timeout: {e}");
    assert!(
        !text.contains("raise the time limit"),
        "advises more time: {e}"
    );
    assert!(!text.contains("smaller"), "advises a smaller size: {e}");
    for size in sizes {
        assert!(e.message.contains(size), "names `{size}`: {e}");
    }
    assert!(
        e.message.contains("more time is unlikely to help"),
        "says more time does not help: {e}"
    );
    // The edge lists of an error follow its hint (`Lists::err`).
    assert!(e.hint.contains("Selected:"), "names the edges: {e}");
    assert!(e.hint.contains("leave these edges out"), "hint: {e}");
    assert!(
        e.hint.contains("before the boolean or earlier `fillet`"),
        "hint: {e}"
    );
}

/// The deadline text of today, with its way out and `--timeout`.
fn assert_deadline_advice(e: &LangError, op: &str) {
    let text = format!("{} {}", e.message, e.hint);
    assert!(
        e.message
            .contains(&format!("the kernel did not finish `{op}`")),
        "{e}"
    );
    assert!(
        text.contains("Way out: a smaller size, fewer edges per call"),
        "way out: {e}"
    );
    assert!(text.contains("--timeout"), "advises --timeout: {e}");
    assert!(!text.contains("unlikely to help"), "{e}");
}

#[test]
fn a_fillet_that_stalls_at_a_quarter_size_too_advises_a_new_construction() {
    // Call 1 is line 7 (it works at once), call 2 the junction fillet, call 3 the trial at a
    // quarter of radius 2.
    let (e, fillets) = stopped(YOKE, "fillet", Stop::Once(2));
    // `fillet` of line 9 is at col 17 (awk index).
    assert_eq!((e.line, e.col), (9, 17), "position: {e}");
    assert_eq!(fillets, 3, "the trial ran, and no other fillet: {e}");
    assert_stalls_at_any_size(&e, "fillet", ["radius 2", "radius 0.5"]);
    assert!(e.hint.contains("Selected: 7 edges"), "{e}");
}

#[test]
fn a_chamfer_that_stalls_at_a_quarter_size_too_advises_a_new_construction() {
    let src = "a = box(10, 10, 10)\nr = a.chamfer(a.edges(\"|Z\"), 2)\n";
    let (e, chamfers) = stopped(src, "chamfer", Stop::FromThenOn(1));
    // `chamfer` of line 2 is at col 7 (awk index).
    assert_eq!((e.line, e.col), (2, 7), "position: {e}");
    assert_eq!(chamfers, 2, "the trial ran: {e}");
    assert_stalls_at_any_size(&e, "chamfer", ["distance 2", "distance 0.5"]);
}

#[test]
fn a_fillet_whose_quarter_size_works_keeps_the_timeout_advice() {
    // Radius 0.25 on the vertical edges of a box works.
    let src = "a = box(10, 10, 10)\nr = a.fillet(a.edges(\"|Z\"), 1)\n";
    let (e, fillets) = stopped(src, "fillet", Stop::Once(1));
    assert_eq!((e.line, e.col), (2, 7), "position: {e}");
    assert_eq!(fillets, 2, "the trial ran: {e}");
    assert_deadline_advice(&e, "fillet");
}

#[test]
fn a_fillet_whose_quarter_size_fails_fast_keeps_the_timeout_advice() {
    // Radius 6 on the vertical edges of a box 10 wide fails at once (two rounds of 6 do not
    // fit on a 10 wide face).
    let src = "a = box(10, 10, 10)\nr = a.fillet(a.edges(\"|Z\"), 24)\n";
    let (e, fillets) = stopped(src, "fillet", Stop::Once(1));
    assert_eq!((e.line, e.col), (2, 7), "position: {e}");
    assert!(fillets >= 2, "the trial ran: {e}");
    assert_deadline_advice(&e, "fillet");
}

/// Review check: a fillet that the spent window refuses before it runs did not stall, so no
/// trial runs past the window. The window of 1 ns is spent before the fillet: building the box
/// alone takes longer, and `box` and `edges` are no long operations.
#[test]
fn a_fillet_refused_by_a_spent_window_runs_no_trial() {
    let src = "a = box(10, 10, 10)\nr = a.fillet(a.edges(\"|Z\"), 1)\n";
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        testing::set_limits_lifted(Some(false));
        let _scope = Scope::start(std::time::Duration::from_nanos(1));
        let out = eval(&OcctKernel, src).map(|_| ());
        let _ = tx.send((out, long_calls("fillet")));
    });
    let (out, fillets) = rx.recv_timeout(HANG_GUARD).expect("eval returns");
    let e = out.expect_err("the spent window stops the fillet");
    assert_eq!((e.line, e.col), (2, 7), "position: {e}");
    assert_eq!(fillets, 0, "no fillet call ran: {e}");
    assert!(
        e.message.contains("the kernel did not finish `fillet`"),
        "{e}"
    );
    assert!(
        !e.message.contains("unlikely to help"),
        "claims a stall of a fillet that never ran: {e}"
    );
}
