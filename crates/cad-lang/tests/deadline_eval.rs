//! T138 acceptance checks: a long kernel operation stopped by the time limit is an eval
//! error at the operation's line and column, with the limit, the elapsed time and a way out.
//!
//! `testing::inject_hang` makes the next call of one kernel operation spin inside its
//! deadline guard, as a kernel loop would. The draft case is the real hang of T110
//! (reproducer A: OCCT's cone–cone intersection; build123d's `draft` hangs the same way in
//! the oracle with a 30 s timeout, T110 Research).

use std::sync::mpsc;
use std::time::{Duration, Instant};

use cad_kernel::deadline::Scope;
use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{testing, OcctKernel};
use cad_lang::{eval, LangError};

const BLOCK: &str = "a = box(10, 10, 10)\n\
                     b = cylinder(2, 20).move(5, 5, -5)\n";

/// Evaluates `src` on a new thread under a window of `limit`, with a hang injected into
/// `op` (if any). An injected hang never ends on its own, so an eval that returns was
/// stopped. Returns the error.
fn stopped(src: &str, limit: Duration, op: Option<&'static str>) -> LangError {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // The draft keeps its own 8 s limit: a window that does not stop it gives that error.
        testing::set_limits_lifted(Some(false));
        let _scope = Scope::start(limit);
        if let Some(op) = op {
            testing::inject_hang(op);
        }
        let _ = tx.send(eval(&OcctKernel, &owned).map(|_| ()));
    });
    match rx.recv_timeout(HANG_GUARD) {
        Ok(Ok(())) => panic!("expected a deadline error for {src:?}"),
        Ok(Err(e)) => e,
        Err(_) => panic!("{src:?} did not return"),
    }
}

fn assert_stopped(e: &LangError, op: &str, line: usize, col: usize, limit_text: &str) {
    assert_eq!((e.line, e.col), (line, col), "position: {e}");
    let m = &e.message;
    assert!(m.contains(&format!("`{op}`")), "op not named: {e}");
    assert!(m.contains("did not finish"), "{e}");
    assert!(m.contains(limit_text), "limit not named: {e}");
    assert!(m.contains("stopped after"), "elapsed time not named: {e}");
    let text = format!("{} {}", e.message, e.hint);
    assert!(text.contains("Way out:"), "no way out: {e}");
    assert!(text.contains("--timeout"), "no way to raise the limit: {e}");
}

#[test]
fn a_stopped_union_is_an_error_at_its_operator() {
    // `+` of line 3 is at col 7 (awk index).
    let src = format!("{BLOCK}c = a + b\n");
    let e = stopped(&src, Duration::from_secs(1), Some("union"));
    assert_stopped(&e, "union", 3, 7, "1 s");
}

#[test]
fn a_stopped_fillet_is_an_error_at_its_method_name() {
    // `fillet` of line 3 is at col 7 (awk index).
    let src = format!("{BLOCK}r = a.fillet(a.edges(\"|Z\"), 1)\n");
    let e = stopped(&src, Duration::from_secs(1), Some("fillet"));
    assert_stopped(&e, "fillet", 3, 7, "1 s");
}

/// The crescent prism of T110 (reproducer A) and its draft at 3.1° and at 3.2°. Which angle
/// loops in OCCT depends on the CPU architecture (T233): 3° and 3.1° loop for minutes on
/// arm64 (9.5 min at 3°, T110) and take 0.24 s on x86_64, where 3.2° runs for more than 60 s.
/// So one of the two drafts loops on each; `draft` is at column 12 of lines 2 and 3 (awk
/// index).
const CRESCENT_DRAFTS: &str = "tool = extrude(circle(10) - circle(8, at=[12, 0]), 40)\n\
     d31 = tool.draft(tool.faces(type=\"cylinder\"), 3.1, XY)\n\
     d32 = tool.draft(tool.faces(type=\"cylinder\"), 3.2, XY)\n";

/// Review check: under the default 60 s window the crescent draft stops at its own 8 s
/// limit. A longer `--timeout` cannot lift that limit, so the error must not advise it.
#[test]
fn the_draft_own_limit_does_not_advise_a_longer_timeout() {
    let src = CRESCENT_DRAFTS;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // This check tests the draft's own limit: keep it under the gate's switch.
        testing::set_limits_lifted(Some(false));
        let _ = tx.send(eval(&OcctKernel, src).map(|_| ()));
    });
    let e = rx
        .recv_timeout(HANG_GUARD)
        .expect("the draft returns")
        .expect_err("the draft stops");
    let text = e.to_string();
    assert!(text.contains("did not finish"), "{text}");
    assert!(!text.contains("--timeout"), "advises --timeout: {text}");
    assert!(
        !text.contains("raise the time limit"),
        "advises a longer limit: {text}"
    );
}

#[test]
fn the_crescent_draft_stops_at_the_eval_limit() {
    // The draft that loops (CRESCENT_DRAFTS) needs minutes. Under a 2 s window it stops at
    // 2 s, not at the draft's own 8 s. The draft must start inside the window, so the window
    // grows when line 1 alone takes more than 0.5 s right then (a loaded machine, T210).
    let tool = "tool = extrude(circle(10) - circle(8, at=[12, 0]), 40)\n";
    let start = Instant::now();
    eval(&OcctKernel, tool).expect("line 1 evaluates");
    let seconds = (4.0 * start.elapsed().as_secs_f64()).ceil().max(2.0) as u64;
    let e = stopped(CRESCENT_DRAFTS, Duration::from_secs(seconds), None);
    assert!(e.line == 2 || e.line == 3, "stops in a draft: {e}");
    assert_stopped(&e, "draft", e.line, 12, &format!("{seconds} s"));
    assert!(
        e.message.contains("cylinder (radius 10)"),
        "names the faces: {e}"
    );
    assert!(e.to_string().contains("cone("), "cone way out: {e}");
}
