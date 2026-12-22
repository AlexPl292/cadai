//! T128 acceptance checks: the sliver-face fillet error names a narrow face only when the
//! selected edges along it fail; a narrow profile round across a shallow kink does not hide
//! the real diagnosis.
//!
//! Provenance: no measured values. The reproducer is the T124 yoke (`edge_convexity.rs`)
//! with its two 7° profile kinks rounded R5 (`fillet2d`), which makes a 0.666-wide cylinder
//! face at (±23.99, 0, 40.02). The expected diagnosis is what the same selection gets without
//! the kink rounds (the T124 yoke, evaluated in the test). The edges along
//! the narrow faces round alone on the base commit (cad eval, valid, 1 solid).

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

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
    match rx.recv_timeout(HANG_GUARD) {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => panic!("expected success for {src:?}, got: {e}"),
        Err(_) => panic!("{src:?} did not finish in {HANG_GUARD:?}"),
    }
}

const YOKE: &str = "xb = 24 - 40 * tan(7)\n\
    outer0 = polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)\n\
    outer = outer0.fillet2d(5, at=[[24, 40], [-24, 40]])\n\
    yt = 10 * cos(2)\n\
    zt = 10 - 10 * sin(2)\n\
    ytop = yt + (70 - zt) * tan(2)\n\
    side = extrude(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), 60, symmetric=true)\n\
    arms = extrude(outer, 40, symmetric=true) & side\n\
    hub = arms + cylinder(13, 27).move(0, 0, 40)\n\
    cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)\n\
    sel = cut.edges() - cut.edges(\">Z\")\n";

#[test]
fn narrow_round_that_works_is_not_blamed() {
    let src = format!("{YOKE}result = sel.fillet(2)\n");
    let e = err(&src);
    // `result = sel.fillet(2)` is line 12; the error is at `fillet`.
    assert_eq!(e.line, 12, "{e}");
    let col = "result = sel.fillet(2)".find("fillet").unwrap() + 1;
    assert_eq!(e.col, col, "{e}");
    for text in [&e.message, &e.hint] {
        assert!(!text.contains("sliver"), "no sliver blame: {e}");
        assert!(!text.contains("cut wall"), "no cut wall: {e}");
    }
}

/// The diagnosis is the one the same selection gets without the kink rounds.
#[test]
fn real_cause_is_the_one_without_kink_rounds() {
    let e = err(&format!("{YOKE}result = sel.fillet(2)\n"));
    let sharp = YOKE.replace("outer0.fillet2d(5, at=[[24, 40], [-24, 40]])", "outer0");
    assert_ne!(sharp, YOKE, "the kink rounds are removed");
    let base = err(&format!("{sharp}result = sel.fillet(2)\n"));
    let kinds = [
        "cannot change from concave to convex",
        "Tried alone and with the selected edges they meet",
    ];
    assert!(
        kinds.iter().any(|k| base.message.contains(k)),
        "without the kink rounds: a split or per-edge diagnosis: {base}"
    );
    for kind in kinds {
        assert_eq!(
            e.message.contains(kind),
            base.message.contains(kind),
            "`{kind}`: with the kink rounds: {e}\nwithout: {base}"
        );
    }
}

#[test]
fn edges_along_the_narrow_round_work_alone() {
    let m = metrics(&format!(
        "{YOKE}result = (sel & cut.edges(created_by=side) & cut.edges(created_by=arms) - cut.edges(created_by=hub)).fillet(2)\n"
    ));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1);
}
