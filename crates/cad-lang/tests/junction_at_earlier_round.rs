//! T227 acceptance checks: a fillet whose edges run into a tangent junction at the end of an
//! earlier fillet statement's face names that statement and the order that works: cut
//! first, then round both selections in one statement.
//!
//! Provenance: ModelMania 2020 P2 (bench run 2026-12-22-1134), reduced. The R1 foot round of
//! the r11 hub on the r40 disc (z 0..10) ends tangent to the hub wall at z = 11, on the
//! circle r = 11. The pocket cut after it opens the hub wall; its vertical edges run up to
//! that circle, where the convex pocket edge continues into the concave foot round. OCCT
//! fails there (build123d too, T222 journal). The junctions lie at the pocket's side lines
//! y' = 0 and y' = -8 (pocket frame turned by 60°) on r = 11, z = 11.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const REPRO: &str = "body = cylinder(40, 10) + cylinder(11, 22)\n\
     foot = body.edges(max_x=11.5, min_x=-11.5, min_z=9.5, max_z=10.5).fillet(1)\n\
     pk = extrude(rect(30, 8).move(0, -4) - circle(11), 20).move(0, 0, 3).rotate(60, Z)\n\
     p = foot - pk\n\
     result = p.edges(\"|Z\", created_by=pk).fillet(1)\n";

/// The program the hint describes: the cut on `body`, then the pocket edges and the foot
/// edges in one fillet statement.
const ONE_STATEMENT: &str = "body = cylinder(40, 10) + cylinder(11, 22)\n\
     pk = extrude(rect(30, 8).move(0, -4) - circle(11), 20).move(0, 0, 3).rotate(60, Z)\n\
     p = body - pk\n\
     result = (p.edges(\"|Z\", created_by=pk, max_z=10.1) + p.edges(max_x=11.5, min_x=-11.5, max_y=11.5, min_y=-11.5, min_z=9.5, max_z=10.5)).fillet(1)\n";

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

#[test]
fn a_junction_at_an_earlier_round_names_it_and_the_one_statement_order() {
    let e = err(REPRO);
    // `fillet` starts at column 39 of line 5 (counted with awk).
    assert_eq!((e.line, e.col), (5, 39), "{e}");
    let text = format!("{} {}", e.message, e.hint);
    assert!(text.contains("tangent junction"), "names the junction: {e}");
    assert!(text.contains("`foot`"), "names the earlier round: {e}");
    assert!(e.hint.contains("one statement"), "one statement: {e}");
    assert!(e.hint.contains("cut"), "cut first: {e}");
    assert!(
        e.hint.contains("`body`"),
        "names the part before the round: {e}"
    );
    assert!(!text.contains("hull circle"), "no hull advice: {e}");
    assert!(!text.contains("narrower"), "no narrower face advice: {e}");
}

#[test]
fn the_one_statement_order_gives_a_valid_solid() {
    let m = eval(&OcctKernel, ONE_STATEMENT).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
    assert_eq!(OcctKernel.solids(m.result()).unwrap().len(), 1);
}

/// A junction away from the earlier round keeps the generic tangent-junction advice. T077's
/// spline-end plate on a boss, with the boss top rounded first.
#[test]
fn a_junction_away_from_an_earlier_round_keeps_the_generic_hint() {
    let src = "plate = extrude(polyline([[0, -12.5], [100, -12.5], [100, 12.5], [10, 12.5], spline([[3, 0], [0, -12.5]])]), 6)\n\
               boss = cylinder(12.5, 20).move(100, 0, 0)\n\
               body0 = plate + boss\n\
               body = body0.edges(created_by=boss, min_z=19.9).fillet(1)\n\
               f = body.fillet(body.edges(created_by=plate, min_z=5.9, max_z=6.1) - body.edges(type=\"circle\"), 2)\n";
    let e = err(src);
    assert!(e.message.contains("tangent junction"), "{e}");
    assert!(e.hint.contains("narrower"), "generic advice: {e}");
    assert!(!e.hint.contains("one statement"), "no order advice: {e}");
}

/// Review check: the earlier round has another radius (R2) than the failing fillet (R1). The
/// hint names the radius of `foot`, so that the one statement does not change it silently.
#[test]
fn the_hint_names_the_radius_of_the_earlier_round() {
    let e = err(&REPRO.replace("max_z=10.5).fillet(1)", "max_z=10.5).fillet(2)"));
    assert!(e.hint.contains("one statement"), "order advice: {e}");
    assert!(e.hint.contains("radius 2"), "names R2 of `foot`: {e}");
}

/// Review check: the example does not point at edges of the part `foot` (on the part cut
/// first, those edges are still sharp and `foot` made none of them).
#[test]
fn the_example_selects_the_sharp_edges_on_the_cut_part() {
    let e = err(REPRO);
    assert!(!e.hint.contains("edges of foot>"), "{e}");
    assert!(!e.hint.contains("created_by=foot"), "{e}");
}
