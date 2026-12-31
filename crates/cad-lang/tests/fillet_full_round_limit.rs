//! T308 acceptance checks: a fillet of radius R on both long edges of a planar face exactly
//! 2R wide, between parallel side planes that face away from each other, fails in OCCT; its
//! limit shape is the full round of that face (radius R). The statement then succeeds with
//! that full round and a note that says so; the other selected edges are rounded on it.
//!
//! Provenance of expected values (analytic; a rib top 2R wide replaced by a half round loses
//! the cross-section 2R·R − πR²/2 = (8 − 2π) for R = 2 per unit length; a concave R2 round adds
//! the spandrel R²(1 − π/4) = 4 − π per unit length):
//! - Free rib 40 × 4 × 10: 1600 − 40·(8 − 2π) = 1280 + 80π.
//! - Rib 60 × 4 × 10 on a plate 60 × 30 × 5, end to end, one concave edge: 9000 + 2400
//!   − 60·(8 − 2π) + 60·(4 − π) = 11160 + 60π.
//! - Two ribs 50 × 4 × 8 on a plate 60 × 40 × 5: 12000 + 2·1600 − 2·50·(8 − 2π)
//!   = 14400 + 200π.

use std::f64::consts::PI;

use cad_kernel::{GeomKind, Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// Volume of a valid one-solid result.
fn volume(m: &Model<OcctShape>) -> f64 {
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    metrics.volume
}

fn assert_close(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs(),
        "volume {got}, expected {want}"
    );
}

/// Radii of the cylindrical faces of the result.
fn cylinder_radii(m: &Model<OcctShape>) -> Vec<f64> {
    OcctKernel
        .faces(m.result())
        .unwrap()
        .iter()
        .filter(|f| f.kind == GeomKind::Cylinder)
        .map(|f| f.radius.unwrap())
        .collect()
}

fn full_round_notes(m: &Model<OcctShape>) -> Vec<&String> {
    m.notes
        .iter()
        .filter(|n| n.contains("full round"))
        .collect()
}

#[test]
fn free_rib_becomes_a_full_round() {
    let m = ok("result = box(40, 4, 10).edges(\">Z\", \"|X\").fillet(2)\n");
    assert_close(volume(&m), 1280.0 + 80.0 * PI);
    let radii = cylinder_radii(&m);
    assert_eq!(radii.len(), 1, "cylinder faces: {radii:?}");
    assert!((radii[0] - 2.0).abs() <= 1e-6, "radius {}", radii[0]);
    let notes = full_round_notes(&m);
    assert_eq!(notes.len(), 1, "notes: {:?}", m.notes);
    // The face: the top of the rib, centred at (20, 2, 10).
    assert!(notes[0].contains("(20, 2, 10)"), "{}", notes[0]);
}

#[test]
fn rib_on_a_plate_with_a_concave_edge() {
    let m = ok("part = box(60, 30, 5) + box(60, 4, 10).move(0, 13, 5)\n\
         result = (part.edges(\"|X\", min_z=14.9) + part.edges(\"|X\", min_z=4.9, max_z=5.1, \
         min_y=12.9, max_y=13.1)).fillet(2)\n");
    assert_close(volume(&m), 11160.0 + 60.0 * PI);
    let notes = full_round_notes(&m);
    assert_eq!(notes.len(), 1, "notes: {:?}", m.notes);
    assert!(notes[0].contains("(30, 15, 15)"), "{}", notes[0]);
}

#[test]
fn two_ribs_in_one_statement() {
    let m = ok(
        "part = box(60, 40, 5) + box(50, 4, 8).move(5, 8, 5) + box(50, 4, 8).move(5, 28, 5)\n\
         result = part.edges(\"|X\", min_z=12.9).fillet(2)\n",
    );
    assert_close(volume(&m), 14400.0 + 200.0 * PI);
    let text = m.notes.join("\n");
    assert!(text.contains("full round"), "{text}");
    assert!(text.contains("(30, 10, 13)"), "{text}");
    assert!(text.contains("(30, 30, 13)"), "{text}");
}

/// No fallback when a selected end edge bounds the face too: the T207 and T148 checks
/// (`fillet_nudge.rs`, `sliver_split.rs`) hold this; here the same rib as `fillet_nudge.rs`.
#[test]
fn selected_end_edges_keep_the_error() {
    let e = err(
        "part = box(60, 30, 5).move(0, -15, -5) + box(50, 4, 10).move(5, -2, 0)\n\
         result = part.edges(min_z=9.9).fillet(2)\n",
    );
    assert!(e.to_string().contains("twice the radius"), "{e}");
}

/// A rib 4 wide at the top whose sides lean out by 5° (the top overhangs): its full round
/// would have radius (w/2)·cos α / (1 − sin α) ≠ 2, so no fallback. 10·tan 5° =
/// 0.8748866352592399.
#[test]
fn drafted_sides_keep_the_error() {
    let e = err("plate = box(40, 20, 5)\n\
         rib = extrude(polygon([[8.8748866352592399, 5], [11.12511336474076, 5], [12, 15], \
         [8, 15]], plane=YZ), 30).move(5, 0, 0)\n\
         part = plate + rib\n\
         result = part.edges(\"|X\", min_z=14.9).fillet(2)\n");
    assert!(e.to_string().contains("twice the radius"), "{e}");
    assert!(!e.to_string().contains("full round"), "{e}");
}

/// The bottom strip between a bore that breaks through the plate bottom and the plate side
/// is 4 wide; one of its side faces is the bore cylinder: no fallback.
#[test]
fn cylinder_side_keeps_an_error() {
    let e = err(
        "part = box(60, 30, 10) - cylinder(5, 60).rotate(90, Y).move(0, 22, 3)\n\
         result = part.edges(\"|X\", max_z=0.1, min_y=25).fillet(2)\n",
    );
    assert!(!e.to_string().contains("full round"), "{e}");
}

/// The rib's full round works, but the plate bottom edge (side face 1.5 tall) fails at R2
/// on that result too: the error is the one of the fillet itself.
#[test]
fn failing_other_edges_give_the_fillet_error() {
    let e = err(
        "part = box(60, 30, 1.5) + box(60, 4, 10).move(0, 13, 1.5)\n\
         result = (part.edges(\"|X\", min_z=11.4) + part.edges(\"|X\", max_z=0.1, max_y=0.1))\
         .fillet(2)\n",
    );
    assert_eq!(e.line, 2, "{e}");
    assert!(e.to_string().contains("twice the radius"), "{e}");
}

/// The plain fillet works at R1.9: two radius-1.9 cylinder faces, no full round.
#[test]
fn working_fillet_is_not_a_full_round() {
    let m = ok("result = box(40, 4, 10).edges(\">Z\", \"|X\").fillet(1.9)\n");
    let radii = cylinder_radii(&m);
    assert_eq!(radii.len(), 2, "cylinder faces: {radii:?}");
    assert!(radii.iter().all(|r| (r - 1.9).abs() <= 1e-9), "{radii:?}");
    assert!(full_round_notes(&m).is_empty(), "notes: {:?}", m.notes);
    // 1600 − 2·40·1.9²(1 − π/4)
    assert_close(volume(&m), 1600.0 - 80.0 * 1.9 * 1.9 * (1.0 - PI / 4.0));
}

/// Review check: a square pillar top is 2R wide both ways. A result of the `|X` edges must
/// round those edges: its round is a cylinder along X (or the statement is an error), never
/// the round across the other two edges (axis along Y).
#[test]
fn square_top_rounds_the_selected_edges() {
    let Ok(m) = eval(
        &OcctKernel,
        "result = box(4, 4, 10).edges(\">Z\", \"|X\").fillet(2)\n",
    ) else {
        return;
    };
    for f in OcctKernel.faces(m.result()).unwrap() {
        if f.kind == GeomKind::Cylinder {
            let axis = f.axis.unwrap();
            assert!(axis[0].abs() > 1.0 - 1e-9, "cylinder axis {axis:?}");
        }
    }
}
