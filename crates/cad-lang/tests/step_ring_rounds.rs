//! T281 acceptance checks: one R2 round of a cutout rim and of the concave step where a plate
//! meets the walls of a thicker ring segment of several axes (the R12 ring ends and the R88
//! inner wall). Reduced from ModelMania 2008 phase 2 (bench run 2026-12-27-0220, session
//! `cadai-job-19182-4`): the plate `frame` is the hull of the hub and the ring segment, so its
//! sides run tangent into the R12 ends; the cutout's R2 corners run tangent into the R88 wall.
//!
//! Provenance (issue #281):
//! - `V0`, the part without rounds: build123d, `tests/oracle/joined_wall_boss_round.py` with
//!   `T274_PART=body`, x0 = 30 (T274): 101366.62903.
//! - The rounds: `tests/oracle/step_ring_rounds.py` integrates the rolling-ball section
//!   h(s) = 2 − √(4 − (2 − s)²) over the plate top in plan (scipy `quad`, no CAD kernel): rim
//!   131.679578 (strips 127.207701 + sharp hole corners 1.204742 + R2 corner bands inside
//!   r < 88 3.267135), each R12 step 14.759907 (Pappus without the plate side's clip:
//!   17.370855), each R88 step 20.329714 (from the rim round's edge on the plate top to the
//!   R12 end). A = V0 − rim + 2·R12 + 2·R88 = 101305.128694; the R12 steps alone
//!   V0 + 2·R12 = 101396.148844.
//! - Tolerance of A: 4.5, the rim parts whose shape the kernel makes at a corner or round end
//!   (the sharp hole corners and the R2 corner bands, 1.20 + 3.27); the strips and the step
//!   rings are exact sections. Tolerance of the R12 steps alone: 0.1 (exact ring sectors).

use cad_kernel::{Concavity, DistPart, GeomKind, Kernel, OcctKernel, SubShape};
use cad_lang::{eval, LangError, Model};

const V0: f64 = 101366.62903;
const V_A: f64 = 101305.128694;
const TOL_A: f64 = 4.5;
const V_R12: f64 = 101396.148844;

const HEAD: &str = "t1 = -30\n\
     t2 = 30\n\
     x0 = 30\n\
     ring_p = polyline([[88 * cos(t1), 88 * sin(t1)], radius_arc([88 * cos(t2), 88 * sin(t2)], 88), radius_arc([112 * cos(t2), 112 * sin(t2)], -12), radius_arc([112 * cos(t1), 112 * sin(t1)], -112), radius_arc([88 * cos(t1), 88 * sin(t1)], -12)])\n\
     hub = cylinder(17.5, 24).move(0, 0, -8)\n\
     frame = extrude(hull([circle(17.5), ring_p]), 8)\n\
     ring = extrude(ring_p, 16).move(0, 0, -4)\n\
     cut_p = fillet2d(circle(88) & rect(88 - x0, 40, at=[(88 + x0) / 2, 0]), 2, at=[[sqrt(88 ^ 2 - 400), -20], [sqrt(88 ^ 2 - 400), 20]])\n\
     cutout = extrude(cut_p, 20).move(0, 0, -5)\n\
     body = hub + frame + ring - cutout\n\
     rim = body.edges(created_by=cutout, min_z=7.9, max_z=8.1) - body.edges(radius=88)\n\
     step = body.edges(created_by=ring, concave=true, min_z=7.9, max_z=8.1)\n";

/// Reproducer A: rim and step in one statement.
const A: &str = "result = (rim + step).fillet(2)\n";
/// Reproducer B: the rim first, then the step on its result.
const B: &str = "a = rim.fillet(2)\n\
     result = a.edges(created_by=ring, concave=true, min_z=7.9, max_z=8.1).fillet(2)\n";
/// The step's R12 edges alone.
const D: &str = "result = (step & body.edges(radius=12)).fillet(2)\n";
/// A variant that still fails: the rim and the step on one side only. The ring round of an
/// R88 edge rounds every edge between the plate top and the R88 wall, so it cannot round one
/// side alone.
const H: &str = "result = (rim + (step & body.edges(min_y=0))).fillet(2)\n";
/// The same with the rim rounded first: only concave step edges, all on `frame`'s top.
const HB: &str = "a = rim.fillet(2)\n\
     result = (a.edges(created_by=ring, concave=true, min_z=7.9, max_z=8.1, min_y=0)).fillet(2)\n";

fn model(tail: &str) -> Model<<OcctKernel as Kernel>::Shape> {
    let src = format!("{HEAD}{tail}");
    match eval(&OcctKernel, &src) {
        Ok(m) => m,
        Err(e) => panic!("expected a solid for {tail:?}, got: {e}"),
    }
}

fn err(tail: &str) -> LangError {
    let src = format!("{HEAD}{tail}");
    match eval(&OcctKernel, &src) {
        Ok(_) => panic!("expected an error for {tail:?}"),
        Err(e) => e,
    }
}

/// The volume of the single valid solid of `m`.
fn solid_volume(m: &Model<<OcctKernel as Kernel>::Shape>) -> f64 {
    let k = OcctKernel;
    let s = m.result();
    assert!(k.is_valid(s).unwrap(), "valid");
    assert_eq!(k.solids(s).unwrap().len(), 1, "one solid");
    k.volume(s).unwrap()
}

/// The point in the middle of a line or circular arc edge.
fn middle(e: &SubShape) -> [f64; 3] {
    match e.kind {
        GeomKind::Line => e.center,
        GeomKind::Circle => {
            let (r, a, o) = (e.radius.unwrap(), e.axis.unwrap(), e.origin.unwrap());
            let n = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
            let a = a.map(|c| c / n);
            let d: [f64; 3] = std::array::from_fn(|i| e.center[i] - o[i]);
            let along = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
            let d: [f64; 3] = std::array::from_fn(|i| d[i] - along * a[i]);
            let n = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            std::array::from_fn(|i| o[i] + r * d[i] / n)
        }
        k => panic!("unexpected selected edge kind {k:?}"),
    }
}

/// Every edge of the selections `rim` and `step` is rounded: no convex or concave edge of the
/// result passes through the middle of a selected edge.
fn every_selected_edge_rounded(m: &Model<<OcctKernel as Kernel>::Shape>) {
    let k = OcctKernel;
    let out = m.result();
    let kinds = k.edge_concavity(out).unwrap();
    let mut points = Vec::new();
    for name in ["rim", "step"] {
        let sel = &m.selections.iter().find(|(n, _)| n == name).unwrap().1;
        points.extend(sel.items.iter().map(middle));
    }
    assert_eq!(points.len(), 9, "5 rim and 4 step edges");
    for p in points {
        let v = k.make_vertex(p).unwrap();
        for (i, kind) in kinds.iter().enumerate() {
            if !matches!(kind, Some(Concavity::Convex | Concavity::Concave)) {
                continue;
            }
            let d = k
                .min_distance(out, DistPart::Edge(i), &v, DistPart::Whole)
                .unwrap();
            assert!(
                d > 1e-3,
                "a {kind:?} edge of the result passes through the selected edge's middle {p:?}"
            );
        }
    }
}

#[test]
fn rim_and_step_round_in_one_statement() {
    let m = model(A);
    let v = solid_volume(&m);
    assert!(
        (V0 - 140.0..=V0 - 20.0).contains(&v),
        "volume {v} not in V0 − 140 … V0 − 20"
    );
    assert!(
        (v - V_A).abs() <= TOL_A,
        "volume {v}, expected {V_A} ± {TOL_A}"
    );
    every_selected_edge_rounded(&m);
}

#[test]
fn rim_first_then_step_gives_the_same_solid() {
    let m = model(B);
    let v = solid_volume(&m);
    assert!(
        (v - V_A).abs() <= TOL_A,
        "volume {v}, expected {V_A} ± {TOL_A}"
    );
    every_selected_edge_rounded(&m);
}

#[test]
fn the_notes_say_how_the_round_was_made() {
    let m = model(A);
    assert!(
        m.notes
            .iter()
            .any(|n| n.contains("without `ring`") && n.contains("joined")),
        "a note names the joined-wall order: {:?}",
        m.notes
    );
    assert!(
        m.notes.iter().any(|n| n.contains("as rings about")),
        "a note names the ring round: {:?}",
        m.notes
    );
    let m = model(B);
    assert!(
        m.notes
            .iter()
            .any(|n| n.contains("line 14") && n.contains("ring about")),
        "a note on the step statement names the ring round: {:?}",
        m.notes
    );
}

/// The R12 step rounds alone end where the R12 ends meet the R88 wall: the rings do not run
/// on along the wall.
#[test]
fn the_end_rounds_alone_stop_at_the_inner_wall() {
    let m = model(D);
    let v = solid_volume(&m);
    assert!(
        (v - V_R12).abs() <= 0.1,
        "volume {v}, expected {V_R12} ± 0.1"
    );
}

/// A recipe never names, as the solid to leave out, a solid that holds selected edges: the
/// part without `frame` has no rim and no step.
#[test]
fn a_failing_variant_never_names_the_plate_that_holds_the_rim() {
    for tail in [H, HB] {
        let e = err(tail);
        let text = format!("{e}");
        assert!(text.contains("tangent junction"), "junction: {e}");
        // The join step of the recipe ends its code span: `o + frame`. A part expression that
        // keeps `frame` (`p = hub + frame - cutout`) is no such step.
        for bad in [
            "without `frame`",
            "wall of `frame`",
            "join `frame`",
            "+ frame`",
            "+ (frame -",
        ] {
            assert!(!text.contains(bad), "names `frame` ({bad}): {e}");
        }
    }
}

/// Review check: a ring of 300 degrees (an annulus less a 60-degree gap, with R12 ends), so its
/// R88 inner wall spans more than half a turn and holds a step edge on each side of the axis
/// (each 138 degrees). The round where one step edge ends at an R12 end must not take away
/// the ring of the step edge on the other side of the axis.
#[test]
fn a_ring_wall_over_half_a_turn_keeps_both_step_rounds() {
    let src = "t = 150\n\
        gap = polygon([[0, 0], [200 * cos(t), 200 * sin(t)], [-200, 200], [-200, -200], [200 * cos(t), -200 * sin(t)]])\n\
        ring_p = (circle(112) - circle(88) - gap) + circle(12, at=[100 * cos(t), 100 * sin(t)]) + circle(12, at=[100 * cos(t), -100 * sin(t)])\n\
        frame = extrude(hull([circle(17.5), ring_p]), 8)\n\
        ring = extrude(ring_p, 16).move(0, 0, -4)\n\
        cut_p = fillet2d(circle(88) & rect(58, 40, at=[59, 0]), 2, at=[[sqrt(88 ^ 2 - 400), -20], [sqrt(88 ^ 2 - 400), 20]])\n\
        cutout = extrude(cut_p, 20).move(0, 0, -5)\n\
        body = frame + ring - cutout\n\
        rim = body.edges(created_by=cutout, min_z=7.9, max_z=8.1) - body.edges(radius=88)\n\
        step = body.edges(created_by=ring, concave=true, min_z=7.9, max_z=8.1)\n\
        result = (rim + step).fillet(2)\n";
    let m = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected a solid, got: {e}"),
    };
    solid_volume(&m);
    every_selected_edge_rounded(&m);
}
