//! T129 acceptance checks: the sliver-face fillet error does not blame a narrow face when
//! the tangent chains through it run into concave edges and fail for the concave/convex
//! split.
//!
//! Provenance: no measured values. The reproducer is the T128 yoke (`sliver_cause.rs`) with
//! U pockets in the outer arm faces (ModelMania 2018 Phase 2 dry run). The narrow faces are
//! the R5 profile rounds at the 7° kinks, cut to 0.604 wide by the pockets. The convex edges
//! along them round together on the base commit (cad eval, valid, 1 solid).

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
    front = rect(80, 90, center=true, plane=XZ).move(0, 0, 40) - offset2d(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 5) - rect(36, 40, center=true, plane=XZ).move(0, 0, 65)\n\
    sp = offset2d(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), -5) & rect(40, 50, center=true, plane=YZ).move(0, 0, 45)\n\
    tool = extrude(front, 30, symmetric=true) & extrude(sp, 60, symmetric=true)\n\
    pk = cut - tool\n\
    sel = pk.edges() - pk.edges(\">Z\")\n";

#[test]
fn narrow_round_on_a_split_chain_is_not_blamed() {
    let src = format!("{YOKE}result = sel.fillet(2)\n");
    let e = err(&src);
    // `result = sel.fillet(2)` is line 16; the error is at `fillet`.
    assert_eq!(e.line, 16, "{e}");
    let col = "result = sel.fillet(2)".find("fillet").unwrap() + 1;
    assert_eq!(e.col, col, "{e}");
    for text in [&e.message, &e.hint] {
        assert!(!text.contains("sliver"), "no sliver blame: {e}");
        assert!(!text.contains("cut wall"), "no cut wall: {e}");
    }
}

/// Review check: a rib 4 wide rounded R2 keeps the "twice the radius" diagnosis, though its
/// edges also run from concave into convex (base commit 8a0510e gives the full-round hint).
#[test]
fn rib_twice_the_radius_keeps_the_full_round_hint() {
    let e = err("plate = box(60, 40, 5)\n\
         rib = box(40, 4, 10).move(10, 18, 5)\n\
         part = plate + rib\n\
         result = (part.edges(created_by=rib) - part.edges(\"<Z\")).fillet(2)\n");
    assert!(e.message.contains("twice the radius"), "{e}");
    assert!(e.hint.contains("full_round"), "{e}");
}

#[test]
fn convex_edges_along_the_narrow_rounds_work_together() {
    let m = metrics(&format!(
        "{YOKE}result = (sel & pk.edges(created_by=tool) & pk.edges(convex=true) + (sel & pk.edges(created_by=side) & pk.edges(created_by=arms) - pk.edges(created_by=hub))).fillet(2)\n"
    ));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1);
}
