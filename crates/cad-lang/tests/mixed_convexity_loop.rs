//! T086 acceptance checks: a fillet of a junction loop that is partly concave (a hub wall
//! meets the arm faces) and partly convex (the hub wall ends at a slot arch) works in two
//! statements: the concave edges first, then the convex ones. The one-statement fillet of the
//! loop runs the same two steps (T202, `mixed_one_statement.rs`).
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

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const YOKE: &str = "u = extrude(rect(48, 40, center=true, plane=XZ).move(0, 0, 20) + circle(24, at=[0, 40], plane=XZ), 22, symmetric=true)\n\
    hub = u + cylinder(13, 27).move(0, 0, 40)\n\
    cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)\n";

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
