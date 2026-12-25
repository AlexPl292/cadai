//! T265 acceptance checks: when cadai's search for the cause of a failed fillet stops, the
//! error still names the edges of the contours that OCCT reports as failed, with OCCT's
//! status, and its hint says what to do with them.
//!
//! Provenance of the faulty contours: OCP `BRepFilletAPI_MakeFillet` (oracle venv) on cadai's
//! STEP export of `p`, every edge but the boss top circle with R2: 4 faulty contours, each
//! `ChFiDS_StartsolFailure` with one edge, midpoints (0, ±11, 51) (lines) and (0, ±13, 51)
//! (circle arcs). The edge texts are analytic: the lines run between the points where the
//! boss circle (radius 13) meets y = ±11, x = ±√(13² − 11²) = ±√48, length 2√48 = 13.8564;
//! the arcs overhang the block, half angle α = asin(√48/13), centroid at distance
//! 13·sin α / α = 12.3262 from the axis.

use std::sync::mpsc;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{self, HANG_GUARD};
use cad_kernel::OcctKernel;
use cad_lang::{eval, LangError};

const REPRODUCER: &str = "\
body = box(48, 22, 51).move(-24, -11, 0)
boss = cylinder(13, 16).move(0, 0, 51)
p = body + boss
result = p.fillet(p.edges() - p.edges(\">Z\"), 2)
";

/// The error of `src` with fillet call `hang_in` hanging at the end of the run's window
/// (the hook of `fillet_probe_hang.rs`), or with no hook.
fn failed(src: &str, hang_in: Option<usize>) -> LangError {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        testing::set_limits_lifted(Some(false));
        let _scope = Scope::start(2 * HANG_GUARD);
        if let Some(nth) = hang_in {
            testing::inject_window_end_at("fillet", nth);
        }
        let _ = tx.send(eval(&OcctKernel, &owned).map(|_| ()));
    });
    match rx
        .recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not return"))
    {
        Ok(()) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

const FAULTY: [&str; 4] = [
    "line (length 13.8564) at (0, -11, 51)",
    "line (length 13.8564) at (0, 11, 51)",
    "circle (radius 13) at (0, -12.3262, 51)",
    "circle (radius 13) at (0, 12.3262, 51)",
];

#[test]
fn a_stopped_search_names_occts_faulty_contours() {
    // Call 1 is the user's fillet; the first trial call hangs.
    let e = failed(REPRODUCER, Some(2));
    // `fillet` of line 4 is at col 12 (awk index).
    assert_eq!((e.line, e.col), (4, 12), "position: {e}");
    assert!(
        e.message.contains("stopped its search for the cause"),
        "{e}"
    );
    let text = format!("{} {}", e.message, e.hint);
    for edge in FAULTY {
        assert!(text.contains(edge), "{edge} not named: {e}");
    }
    assert!(text.contains("no starting solution"), "{e}");
    let hint = e.hint.to_lowercase();
    assert!(hint.contains("leave"), "hint: {}", e.hint);
    assert!(hint.contains("later statement"), "hint: {}", e.hint);
    assert!(hint.contains("smaller radius"), "hint: {}", e.hint);
}

/// A selection without OCCT faulty contours keeps the stopped-search message of T191. OCP:
/// R6 on the 4 vertical edges of a 10 cube gives `NbFaultyContours() = 0`
/// (`NbFaultyVertices() = 4`).
#[test]
fn a_stopped_search_without_faulty_contours_keeps_its_message() {
    let e = failed(
        "a = box(10, 10, 10)\nr = a.fillet(a.edges(\"|Z\"), 6)\n",
        Some(2),
    );
    assert!(
        e.message.contains("stopped its search for the cause"),
        "{e}"
    );
    assert!(!e.message.contains("no starting solution"), "{e}");
}
