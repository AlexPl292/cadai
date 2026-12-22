//! T087 acceptance checks: a fillet that runs into a tangent contact at the end of a face
//! that an earlier fillet statement made names that statement and gives an order that
//! works, not "move the boss".
//!
//! Reproducer (ModelMania 2018 yoke): tapered arms with an R24 top, a hub r13 from z = 40
//! to 67, a slot with an r11 arch cut through. `cc` rounds the concave hub junction; then
//! the arm outlines run into the ends of the `cc` faces at tangent contacts.
//!
//! Provenance of the volume of the order that works (arm outlines, then the hub junction,
//! then the slot rims): build123d, the same three stages (oracle/measure.py, Gauss-Kronrod:
//! 35177.256746522144; 58 faces, 127 edges). build123d `.volume` (35177.80) is off by
//! 1.5e-5 on these spline fillet faces.

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const YOKE: &str = "h = 67\n\
    c = 40\n\
    ro = 24\n\
    ri = 11\n\
    a = 7\n\
    b = 2\n\
    xb = ro - c * tan(a)\n\
    outer = polyline([[-xb, 0], [xb, 0], [ro, c], arc([0, c + ro], [-ro, c]), [-xb, 0]], plane=XZ)\n\
    slot = rect(2 * ri, c + 1, center=true, plane=XZ).move(0, 0, (c - 1) / 2) + circle(ri, at=[0, c], plane=XZ)\n\
    yt = 10 * cos(b)\n\
    zt = 10 - 10 * sin(b)\n\
    ytop = yt + (70 - zt) * tan(b)\n\
    side = extrude(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), 60, symmetric=true)\n\
    arms = extrude(outer, 40, symmetric=true) & side\n\
    hub = arms + cylinder(13, h - c).move(0, 0, c)\n\
    cut = hub - extrude(slot, 40, symmetric=true)\n";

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

#[test]
fn contact_at_an_earlier_fillet_names_that_fillet() {
    let e = err(&format!(
        "{YOKE}cc = (cut.edges(created_by=hub) - cut.edges(\">Z\") - cut.edges(\"|Z\") - cut.edges(created_by=cut)).fillet(2)\n\
         rest = cc.edges() - cc.edges(created_by=cc) - cc.edges(\">Z\") - (cc.edges(created_by=cut) & cc.edges(created_by=hub))\n\
         result = rest.fillet(2)\n"
    ));
    // `fillet` starts at column 15 of line 19 (counted with awk).
    assert_eq!((e.line, e.col), (19, 15), "{e}");
    assert!(
        e.message.contains("tangent contact"),
        "names the contact: {e}"
    );
    assert!(
        e.message.contains("`cc`"),
        "names `cc` as the maker of a face at the contact: {e}"
    );
    assert!(!e.hint.contains("on the boss"), "no boss to move: {e}");
    assert!(
        e.hint.contains("`cc`") && e.hint.contains("`cut`"),
        "the hint orders the edges before `cc`, on `cut`: {e}"
    );
}

#[test]
fn following_the_hint_works() {
    let m = metrics(&format!(
        "{YOKE}o = (cut.edges() - cut.edges(created_by=hub) - cut.edges(created_by=cut) - cut.edges(\"<Z\")).fillet(2)\n\
         cc = (o.edges(created_by=hub) - o.edges(\">Z\") - o.edges(\"|Z\") - o.edges(created_by=cut) - o.edges(created_by=o)).fillet(2)\n\
         result = (cc.edges(created_by=cut) - cc.edges(\"<Z\") - cc.edges(created_by=cc)).fillet(2)\n"
    ));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1);
    let want = 35177.256746522144;
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume {}, expected {want}",
        m.volume
    );
}

/// Review check: a statement that makes a feature and rounds other edges tags both with its
/// name. A contact of that feature (the T074 tube touching the top face) is not the end of
/// the round, so the T074 advice stays (the base commit gave it for these inputs).
#[test]
fn feature_made_with_a_round_keeps_the_move_hint() {
    let e = err("c = 30\n\
         yc = sqrt(60 * 60 - c * c)\n\
         tx = c * 40 / 60\n\
         ty = yc * 20 / 60\n\
         outline = polyline([[tx, ty], arc([c + 20, 0], [tx, -ty]), arc([0, -(yc - 40)], [-tx, -ty]), arc([-c - 20, 0], [-tx, ty]), arc([0, yc - 40], [tx, ty])])\n\
         body = extrude(outline, 30)\n\
         joined = (body + cylinder(13, 40).rotate(-90, X).move(0, -20, 17)).edges(\"<Z\").fillet(1)\n\
         f = (joined.edges(created_by=joined) & joined.edges(created_by=body) & joined.edges(min_z=5)).fillet(3)\n");
    assert!(
        e.message.contains("tangent contact"),
        "names the contact: {e}"
    );
    assert!(
        e.hint.contains("`.move(0, 0, -0.001)`"),
        "keeps the move hint: {e}"
    );
}

/// Review check: when the earlier round is in the failing statement itself, the hint does
/// not order the edges before or after that same statement.
#[test]
fn round_in_the_same_statement_is_not_ordered_against_itself() {
    let e = err(&format!(
        "{YOKE}result = (cut.edges(created_by=hub) - cut.edges(\">Z\") - cut.edges(\"|Z\") - cut.edges(created_by=cut)).fillet(2).edges(\"%ELLIPSE\", created_by=arms, min_z=41).fillet(2)\n"
    ));
    assert!(
        e.message.contains("tangent contact"),
        "names the contact: {e}"
    );
    assert!(
        !e.hint.contains("before `result`") && !e.hint.contains("then `result`"),
        "does not order `result` against itself: {e}"
    );
}
