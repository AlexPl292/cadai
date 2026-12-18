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
use std::time::Duration;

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
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => panic!("expected success for {src:?}, got: {e}"),
        Err(_) => panic!("{src:?} did not finish in 60 s"),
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
