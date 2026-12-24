//! T257 acceptance checks: a failed fillet names tangent contacts only when they are the cause.
//!
//! Provenance (all values analytic):
//! - `PART` (ModelMania 2009 P1 style arm, reduced from bench run 2026-12-24-1250): the floor's
//!   small hull circle has radius 12.5 − 3·tan 4°, the drafted small boss foot (z = 6, the
//!   floor top) has radius 12.5 − 6·tan 4° = 12.080435. Between them a strip of width
//!   3·tan 4° = 0.209788 lies between the arm side and the boss foot. The rib's tangent seams
//!   are smooth joins that the contact search reports, but the rib's edges alone round fine
//!   at R2 (base 933b619): the strip, not the seams, makes the fillet fail.
//! - With the hull circle 12.5 − 6·tan 4° there is no strip, and the same fillet works on the
//!   base (933b619): a regression guard.

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const PART: &str = "ta = tan(4)\n\
    band = fillet2d(fillet2d(fillet2d(fillet2d(polygon([[-40, 30], [50, 30], [85, 0], [140, 0], [140, 6], [87.2195, 6], [52.2195, 36], [-40, 36]], plane=XZ), 20, at=[50, 30]), 20, at=[85, 0]), 14, at=[87.2195, 6]), 26, at=[52.2195, 36])\n\
    floor = extrude(band, 100, symmetric=true) & extrude(hull([circle(30 - 3 * ta), circle(SMALL, at=[125, 0])]), 80)\n\
    body = floor + cone(12.5, 12.5 - 20 * ta, 20).move(125, 0, 0)\n\
    part = rib(body, [[25, 70], [34.3496, 70], radius_arc([47.3654, 65.1851], -20), [94.4641, 24.8149], radius_arc([107.4799, 20], 20), [118, 20]], 6, plane=XZ, draft=4, direction=[0, -1])\n\
    result = (part.edges(convex=true) + part.edges(concave=true) - part.edges(max_z=0.5)).fillet(2)\n";

fn part(small: &str) -> String {
    PART.replace("SMALL", small)
}

/// Evaluates in a thread with a time limit.
fn run(src: &str) -> Result<Metrics, LangError> {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let out =
            eval(&OcctKernel, &owned).map(|m| OcctKernel.metrics(m.result()).expect("metrics"));
        let _ = tx.send(out);
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
}

#[test]
fn strip_at_boss_foot_is_named_not_the_rib_seams() {
    let src = part("12.5 - 3 * ta");
    let e = match run(&src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    };
    let text = format!("{} {}", e.message, e.hint);
    assert!(!text.contains("tangent contact"), "names a contact: {e}");
    assert!(text.contains("12.0804"), "names the boss foot circle: {e}");
    assert!(text.contains("0.2098"), "names the strip width: {e}");
}

#[test]
fn no_strip_rounds_to_one_valid_solid() {
    let src = part("12.5 - 6 * ta");
    let m = run(&src).unwrap_or_else(|e| panic!("expected success for {src:?}, got: {e}"));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1, "one solid");
}
