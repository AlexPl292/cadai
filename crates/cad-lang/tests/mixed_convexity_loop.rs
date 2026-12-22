//! T086 acceptance checks: a fillet of a junction loop that is partly concave (a hub wall
//! meets the arm faces) and partly convex (the hub wall ends at a slot arch) names the two
//! parts and the order that works: the concave edges first, then the convex ones.
//!
//! Reproducer: a U of 48 × 40 + a disc r24 at (0, 40) on XZ, 22 thick; a hub r13 from
//! z = 40 to 67; then a slot 22 wide with an r11 arch at z = 40 cut through all of it. The
//! hub wall (r13) is wider than the arm (±11), so it meets the R24 arm surface and the arm
//! side planes (concave) and ends at the slot arch (convex).
//!
//! Provenance of the two-stage volume: build123d, the same two stages (oracle/measure.py,
//! Gauss-Kronrod: 40991.25609273811; build123d `.volume` 40991.26419830257 agrees to 2e-7).
//! In build123d the one-statement fillet of all 9 loop edges fails too.

use std::sync::mpsc;
use std::time::Duration;

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const YOKE: &str = "u = extrude(rect(48, 40, center=true, plane=XZ).move(0, 0, 20) + circle(24, at=[0, 40], plane=XZ), 22, symmetric=true)\n\
    hub = u + cylinder(13, 27).move(0, 0, 40)\n\
    cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)\n";

const CONCAVE: [&str; 2] = ["spline (length 26.9149)", "line (length 14.4342)"];
const CONVEX: &str = "spline (length 15.655)";

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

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
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => panic!("expected success for {src:?}, got: {e}"),
        Err(_) => panic!("{src:?} did not finish in 60 s"),
    }
}

/// The message names the concave edges before the convex ones, says which is which, and
/// the hint gives the order.
fn assert_split(e: &LangError) {
    // T201: lists of more than 2 items follow the hint.
    let text = e.to_string();
    let m = &text;
    assert!(m.contains("concave"), "says concave: {e}");
    assert!(m.contains("convex"), "says convex: {e}");
    let convex_at = m
        .find(CONVEX)
        .unwrap_or_else(|| panic!("names the convex edge `{CONVEX}`: {e}"));
    for c in CONCAVE {
        let at = m
            .find(c)
            .unwrap_or_else(|| panic!("names the concave edge `{c}`: {e}"));
        assert!(at < convex_at, "names `{c}` before the convex edges: {e}");
        assert!(
            !m[convex_at..].contains(c),
            "does not list `{c}` with the convex edges: {e}"
        );
    }
    assert!(
        m[..convex_at].contains("concave"),
        "the concave list comes first: {e}"
    );
    assert!(
        !m.contains("keep them in one selection"),
        "no one-selection advice: {e}"
    );
    assert!(
        e.hint.contains("concave edges first"),
        "hint gives the order: {e}"
    );
}

#[test]
fn mixed_loop_names_concave_then_convex() {
    let e = err(&format!(
        "{YOKE}result = (cut.edges(created_by=hub) - cut.edges(\">Z\")).fillet(2)\n"
    ));
    // `fillet` starts at column 56 of line 4 (counted with awk).
    assert_eq!((e.line, e.col), (4, 56), "{e}");
    assert_split(&e);
}

#[test]
fn mixed_loop_with_a_small_radius_gives_the_same_split() {
    let e = err(&format!(
        "{YOKE}result = (cut.edges(created_by=hub) - cut.edges(\">Z\")).fillet(0.5)\n"
    ));
    assert_eq!((e.line, e.col), (4, 56), "{e}");
    assert_split(&e);
    assert!(
        !e.hint.contains("smaller radius"),
        "no smaller-radius hint: {e}"
    );
}

#[test]
fn following_the_hint_works() {
    let m = metrics(&format!(
        "{YOKE}a = (cut.edges(created_by=hub) - cut.edges(\">Z\") - cut.edges(created_by=cut)).fillet(2)\n\
         result = (a.edges(type=\"spline\", created_by=cut) & a.edges(created_by=hub)).fillet(2)\n"
    ));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1);
    let want = 40991.25609273811;
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume {}, expected {want}",
        m.volume
    );
}
