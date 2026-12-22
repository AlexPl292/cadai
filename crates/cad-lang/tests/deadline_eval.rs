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
use cad_kernel::{testing, OcctKernel};
use cad_lang::{eval, LangError};

/// Margin over the limit for the stop.
const MARGIN: Duration = Duration::from_secs(3);

const BLOCK: &str = "a = box(10, 10, 10)\n\
                     b = cylinder(2, 20).move(5, 5, -5)\n";

/// Evaluates `src` on a new thread under a window of `limit`, with a hang injected into
/// `op` (if any). Returns the error and how long the eval ran.
fn stopped(src: &str, limit: Duration, op: Option<&'static str>) -> (LangError, Duration) {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _scope = Scope::start(limit);
        if let Some(op) = op {
            testing::inject_hang(op);
        }
        let t = Instant::now();
        let out = eval(&OcctKernel, &owned).map(|_| ());
        let _ = tx.send((out, t.elapsed()));
    });
    let (out, took) = rx
        .recv_timeout(limit + MARGIN + Duration::from_secs(5))
        .unwrap_or_else(|_| panic!("{src:?} did not return"));
    match out {
        Ok(()) => panic!("expected a deadline error for {src:?}"),
        Err(e) => {
            assert!(took < limit + MARGIN, "took {took:?}: {e}");
            (e, took)
        }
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
    let (e, _) = stopped(&src, Duration::from_secs(1), Some("union"));
    assert_stopped(&e, "union", 3, 7, "1 s");
}

#[test]
fn a_stopped_fillet_is_an_error_at_its_method_name() {
    // `fillet` of line 3 is at col 7 (awk index).
    let src = format!("{BLOCK}r = a.fillet(a.edges(\"|Z\"), 1)\n");
    let (e, _) = stopped(&src, Duration::from_secs(1), Some("fillet"));
    assert_stopped(&e, "fillet", 3, 7, "1 s");
}

/// Review check: under the default 60 s window the crescent draft stops at its own 8 s
/// limit. A longer `--timeout` cannot lift that limit, so the error must not advise it.
#[test]
fn the_draft_own_limit_does_not_advise_a_longer_timeout() {
    let src = "tool = extrude(circle(10) - circle(8, at=[12, 0]), 40)\n\
               result = tool.draft(tool.faces(type=\"cylinder\"), 3, XY)\n";
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // This check tests the draft's own limit: keep it under the gate's switch.
        testing::set_limits_lifted(Some(false));
        let _ = tx.send(eval(&OcctKernel, src).map(|_| ()));
    });
    let e = rx
        .recv_timeout(Duration::from_secs(20))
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
    // T110 reproducer A at 3°: OCCT needs 9.5 min. Under a 2 s window it stops at 2 s, not
    // at the draft's own 8 s.
    let src = "tool = extrude(circle(10) - circle(8, at=[12, 0]), 40)\n\
               result = tool.draft(tool.faces(type=\"cylinder\"), 3, XY)\n";
    let (e, _) = stopped(src, Duration::from_secs(2), None);
    assert_stopped(&e, "draft", 2, 15, "2 s");
    assert!(
        e.message.contains("cylinder (radius 10)"),
        "names the faces: {e}"
    );
    assert!(e.to_string().contains("cone("), "cone way out: {e}");
}
