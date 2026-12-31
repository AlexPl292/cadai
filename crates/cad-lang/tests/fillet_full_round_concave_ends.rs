//! T309 acceptance checks: the T308 full-round fallback of a failed fillet also takes a face
//! 2R wide whose selected edges are its two long edges plus edges at its ends where it meets
//! other material at a concave edge. It makes the full round of the face, then fillets with R
//! the other selected edges and the edges the round made in place of the selected end edges.
//!
//! Provenance of expected values (analytic), R = 2, for the rib 60 × 4 × 10 between two walls
//! 10 × 30 × 20 on a plate 80 × 30 × 5:
//! - A = R²(1 − π/4) = 4(1 − π/4): cross-section of a concave R2 round (the spandrel).
//! - c = R(10 − 3π)/(3(4 − π)): distance of the spandrel centroid from its corner, along
//!   each leg.
//! - Base: 80·30·5 + 2·10·30·20 + the rib with its full round, 60·4·8 + 60·(πR²/2) = 60·2π.
//! - Each end round where the half round meets a wall is a half torus around the rib axis: the
//!   spandrel at distance 2 + c from the axis turned by π (Pappus): π·(2 + c)·A.
//! - The round runs on along the tangent vertical edges where the rib sides meet the wall,
//!   from the tangent line (z = 8) down to the plate top (z = 0): 2 straight runs of length 8
//!   per end, 8·A each.

use std::f64::consts::PI;

use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, Model};

const PART: &str = "plate = box(80, 30, 5).move(0, 0, -5)\n\
     walls = box(10, 30, 20) + box(10, 30, 20).move(70, 0, 0)\n\
     rib = box(60, 4, 10).move(10, 13, 0)\n\
     b = plate + walls + rib\n";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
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

fn spandrel() -> (f64, f64) {
    let a = 4.0 * (1.0 - PI / 4.0);
    let c = 2.0 * (10.0 - 3.0 * PI) / (3.0 * (4.0 - PI));
    (a, c)
}

fn base() -> f64 {
    80.0 * 30.0 * 5.0 + 2.0 * 10.0 * 30.0 * 20.0 + 60.0 * 4.0 * 8.0 + 60.0 * 2.0 * PI
}

/// The note of the fallback says `full round` and names the rib top, centred at (40, 15, 10).
fn assert_full_round_note(m: &Model<OcctShape>) {
    let notes: Vec<&String> = m
        .notes
        .iter()
        .filter(|n| n.contains("full round"))
        .collect();
    assert_eq!(notes.len(), 1, "notes: {:?}", m.notes);
    assert!(notes[0].contains("(40, 15, 10)"), "{}", notes[0]);
}

/// The reproducer of the task: every edge of the rib top, both ends concave at the walls.
#[test]
fn rib_top_between_walls_with_all_edges() {
    let m = ok(&format!(
        "{PART}result = b.fillet(b.face(created_by=rib, min_z=9).edges(), 2)\n"
    ));
    let (a, c) = spandrel();
    // base + 2 half tori + 4 straight runs of length 8 (26337.66…)
    assert_close(
        volume(&m),
        base() + 2.0 * PI * (2.0 + c) * a + 2.0 * 2.0 * 8.0 * a,
    );
    assert_full_round_note(&m);
}

/// The long pair and the end edge at x = 10 only: one half torus and two straight runs; the
/// end at x = 70 stays sharp.
#[test]
fn rib_top_with_one_end_edge() {
    let m = ok(&format!(
        "{PART}top = b.face(created_by=rib, min_z=9)\n\
         result = b.fillet(top.edges(\"|X\") + top.edges(\"|Y\", max_x=20), 2)\n"
    ));
    let (a, c) = spandrel();
    assert_close(volume(&m), base() + PI * (2.0 + c) * a + 2.0 * 8.0 * a);
    assert_full_round_note(&m);
}

/// The full round works, but the plate bottom edge (side face 1.5 tall) fails at R2 after it:
/// the statement gives the fillet's own error.
#[test]
fn failing_fillet_after_the_round_gives_the_fillet_error() {
    let src = "plate = box(80, 30, 1.5).move(0, 0, -1.5)\n\
         walls = box(10, 30, 20) + box(10, 30, 20).move(70, 0, 0)\n\
         rib = box(60, 4, 10).move(10, 13, 0)\n\
         b = plate + walls + rib\n\
         result = b.fillet(b.face(created_by=rib, min_z=9).edges() \
         + b.edges(\"|X\", max_z=-1.4, max_y=0.1), 2)\n";
    let e = match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    };
    assert_eq!(e.line, 5, "{e}");
    assert!(e.to_string().contains("twice the radius"), "{e}");
}
