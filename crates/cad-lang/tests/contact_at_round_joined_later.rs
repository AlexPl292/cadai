//! T268 acceptance checks: a fillet that runs into a tangent contact at the end of an
//! earlier round's face, where the failing edges come from a solid joined after that round,
//! names that solid and the order that works (join it before the round), not "apply the
//! fillet on the round's input", where those edges do not exist.
//!
//! Reproducer (ModelMania 2018 yoke, bench run 2026-12-25-1306): `yoke_r` rounds the arms,
//! then `body = yoke_r + boss` joins the hub; the hub junction edges carry the tag `boss`.
//!
//! Provenance of the volume of the order that works (join the boss, round the arm outlines,
//! then the junction, then the slot rims): build123d, the same staged construction, each
//! stage's edges picked by the centers cadai lists for its selectors (OCCT adds the tangent
//! edges), measured with oracle/measure.py (Gauss-Kronrod): 36241.45520149458; 54 faces,
//! 123 edges, valid, 1 solid. build123d `.volume` (36242.47) is off by 2.8e-5 on these
//! spline fillet faces.

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const PARTS: &str = "front = polyline([[-19.09, 0], [19.09, 0], [24, 40], arc([0, 64], [-24, 40])], plane=XZ)\n\
    side = polyline([[-10, 0], [10, 0], [12, 70], [-12, 70]], plane=YZ)\n\
    slot = extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 60, symmetric=true)\n";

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
fn edges_of_a_solid_joined_after_the_round_name_that_solid() {
    let e = err(&format!(
        "{PARTS}yoke = (extrude(front, 30, symmetric=true) & extrude(side, 60, symmetric=true)) - slot\n\
         yoke_r = (yoke.edges() - yoke.edges(\"<Z\")).fillet(2)\n\
         boss = cylinder(13, 27).move(0, 0, 40) - slot\n\
         body = yoke_r + boss\n\
         result = (body.edges(created_by=boss) - body.edges(\">Z\") - body.edges(\"|Z\")).fillet(2)\n"
    ));
    // `fillet` starts at column 78 of line 8 (counted with awk).
    assert_eq!((e.line, e.col), (8, 78), "{e}");
    assert!(
        e.message.contains("tangent contact"),
        "names the contact: {e}"
    );
    assert!(e.message.contains("`yoke_r`"), "names the round: {e}");
    assert!(
        !e.hint.contains("on `yoke`"),
        "does not send the edges to `yoke`, where they do not exist: {e}"
    );
    let hint = e.hint.to_lowercase();
    assert!(
        hint.contains("`boss`") && hint.contains("after `yoke_r`"),
        "names `boss` as joined after `yoke_r`: {e}"
    );
    assert!(
        hint.contains("join `boss`") && hint.contains("before `yoke_r`"),
        "tells to join `boss` before `yoke_r` rounds: {e}"
    );
    assert!(
        hint.contains("created_by=boss"),
        "tells to round `yoke_r`'s edges without the edges `boss` makes: {e}"
    );
}

/// The text between the first `` ` `` after `after` and the next `` ` `` in `hint`.
fn quoted_after<'a>(hint: &'a str, after: &str) -> &'a str {
    let rest = &hint[hint
        .find(after)
        .unwrap_or_else(|| panic!("no {after:?} in {hint}"))..];
    let start = rest.find('`').expect("a quote") + 1;
    let end = start + rest[start..].find('`').expect("a closing quote");
    &rest[start..end]
}

/// Review check: the program the hint spells out (the join it gives, `yoke_r`'s selection
/// with the part it adds, then the failing selection on that result) builds the part.
#[test]
fn following_the_hint_works() {
    let e = err(&format!(
        "{PARTS}yoke = (extrude(front, 30, symmetric=true) & extrude(side, 60, symmetric=true)) - slot\n\
         yoke_r = (yoke.edges() - yoke.edges(\"<Z\")).fillet(2)\n\
         boss = cylinder(13, 27).move(0, 0, 40) - slot\n\
         body = yoke_r + boss\n\
         result = (body.edges(created_by=boss) - body.edges(\">Z\") - body.edges(\"|Z\")).fillet(2)\n"
    ));
    let join = quoted_after(&e.hint, "rounds: ");
    let add = quoted_after(&e.hint, "(add ");
    let m = metrics(&format!(
        "{PARTS}yoke = (extrude(front, 30, symmetric=true) & extrude(side, 60, symmetric=true)) - slot\n\
         boss = cylinder(13, 27).move(0, 0, 40) - slot\n\
         {join}\n\
         yoke_r = (j.edges() - j.edges(\"<Z\") {add}).fillet(2)\n\
         result = (yoke_r.edges(created_by=boss) - yoke_r.edges(\">Z\") - yoke_r.edges(\"|Z\")).fillet(2)\n"
    ));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1);
}

/// Guard: an order that works on this geometry (valid at the base commit too).
#[test]
fn joining_the_boss_first_works() {
    let m = metrics(&format!(
        "{PARTS}arms = extrude(front, 30, symmetric=true) & extrude(side, 60, symmetric=true)\n\
         boss = cylinder(13, 27).move(0, 0, 40)\n\
         cut = (arms + boss) - slot\n\
         o = (cut.edges(created_by=arms) - cut.edges(created_by=boss) - cut.edges(created_by=cut) - cut.edges(\"<Z\")).fillet(2)\n\
         cc = (o.edges(created_by=boss) - o.edges(\">Z\") - o.edges(\"|Z\") - o.edges(created_by=cut) - o.edges(created_by=o)).fillet(2)\n\
         result = (cc.edges(created_by=cut) - cc.edges(\"<Z\") - cc.edges(created_by=cc)).fillet(2)\n"
    ));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1);
    let want = 36241.45520149458;
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume {}, expected {want}",
        m.volume
    );
}
