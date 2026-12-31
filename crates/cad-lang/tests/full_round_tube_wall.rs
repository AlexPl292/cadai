//! T310 acceptance checks: `full_round` and the T308/T309 full-round fallback of a failed
//! fillet take a planar face between two coaxial cylinders (radii r and r + 2R) when the face
//! contains their axis (the radial end of a tube wall). The round is a half cylinder of
//! radius R whose axis is parallel to the cylinder axis at distance r + R from it and at
//! distance R from the face's plane, tangent to both cylinders and to that plane.
//!
//! Provenance of expected values (analytic): a tube R25/R21, 14 long, with one quarter cut
//! away leaves 3/4 of the annulus, 0.75·π·(25² − 21²)·14. Rounding one end face removes the
//! annular sector between the face and the radial plane through the round's axis, at the
//! angle φ = asin(R/(r + R)) = asin(2/23) from the face, area (25² − 21²)/2·φ, less the half
//! disc πR²/2 = 2π that stays, along the 14 long face.

use std::f64::consts::PI;

use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, Model};

/// The quarter-cut tube of the task: the end faces x = 0 (z −25..−21) and z = 0 (x −25..−21).
const TUBE: &str = "tube = (cylinder(25, 14) - cylinder(21, 14)).rotate(-90, X)\n\
     q = tube - box(30, 20, 30).move(-30, -3, -30)\n";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn fails(src: &str) -> String {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e.to_string(),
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

/// 3/4 of the tube: 0.75·π·(25² − 21²)·14.
fn three_quarters() -> f64 {
    0.75 * PI * (25.0f64.powi(2) - 21.0f64.powi(2)) * 14.0
}

/// Material one full round takes away: 14·((25² − 21²)/2·φ − 2π), φ = asin(2/23).
fn one_round() -> f64 {
    let phi = (2.0f64 / 23.0).asin();
    14.0 * ((25.0f64.powi(2) - 21.0f64.powi(2)) / 2.0 * phi - 2.0 * PI)
}

fn full_round_notes(m: &Model<OcctShape>) -> usize {
    m.notes.iter().filter(|n| n.contains("full round")).count()
}

/// The reproducer: fillet R2 on both long edges of the 4 thick wall end.
#[test]
fn fillet_of_a_tube_wall_end_is_its_full_round() {
    let m = ok(&format!(
        "{TUBE}result = q.fillet(q.face(min_x=-0.1, max_x=0.1).edges(\"|Y\"), 2)\n"
    ));
    let want = three_quarters() - one_round();
    assert!((want - 6045.379971772549).abs() < 1e-9);
    assert_close(volume(&m), want);
    assert_eq!(full_round_notes(&m), 1, "notes: {:?}", m.notes);
}

/// `full_round` on the same face gives the same volume.
#[test]
fn full_round_of_a_tube_wall_end() {
    let m = ok(&format!(
        "{TUBE}result = q.face(min_x=-0.1, max_x=0.1).full_round()\n"
    ));
    assert_close(volume(&m), three_quarters() - one_round());
}

/// Both wall ends (normals −x and −z) in one fillet: two rounds.
#[test]
fn fillet_of_both_tube_wall_ends() {
    let m = ok(&format!("{TUBE}result = q.fillet(q.edges(\"|Y\"), 2)\n"));
    assert_close(volume(&m), three_quarters() - 2.0 * one_round());
    assert_eq!(full_round_notes(&m), 1, "notes: {:?}", m.notes);
}

/// R1.9 on the 4 thick end: the plain fillet works, no full round.
#[test]
fn smaller_radius_stays_a_plain_fillet() {
    let m = ok(&format!(
        "{TUBE}result = q.fillet(q.face(min_x=-0.1, max_x=0.1).edges(\"|Y\"), 1.9)\n"
    ));
    volume(&m);
    assert_eq!(full_round_notes(&m), 0, "notes: {:?}", m.notes);
}

/// The bore (R21.5) is not coaxial with the outside: its axis is 0.5 above, so the face x = 0
/// is still 4 wide (z −25..−21) and holds both axes. No full round.
const OFF_AXIS_BORE: &str =
    "tube = (cylinder(25, 14) - cylinder(21.5, 14).move(0, -0.5, 0)).rotate(-90, X)\n\
     q = tube - box(30, 20, 30).move(-30, -3, -30)\n";

#[test]
fn full_round_between_cylinders_that_are_not_coaxial_fails() {
    let e = fails(&format!(
        "{OFF_AXIS_BORE}result = q.face(min_x=-0.1, max_x=0.1).full_round()\n"
    ));
    assert!(e.contains("no two of its neighbour faces"), "{e}");
}

#[test]
fn fillet_between_cylinders_that_are_not_coaxial_keeps_its_error() {
    let e = fails(&format!(
        "{OFF_AXIS_BORE}result = q.fillet(q.face(min_x=-0.1, max_x=0.1).edges(\"|Y\"), 2)\n"
    ));
    assert!(e.contains("fail together"), "{e}");
}

/// A 30 long tube with a window x −30..0, y 8..22: the face x = 0 ends at concave edges
/// against the window walls. After its full round, each round end edge (a concave semicircle
/// on a wall) runs tangentially into the convex edge where that wall meets the outside (or
/// the bore) cylinder, and no constant-radius round passes from concave to convex there:
/// the plain fillet fails at every radius, and build123d's `fillet` of the end edges of an
/// explicitly built full round fails on one and gives a wrong solid on the other (volume
/// lower than before the concave round). The statement keeps an error; it must not give
/// such a solid.
#[test]
fn window_wall_end_with_concave_ends_keeps_an_error() {
    let e = fails(
        "tube = (cylinder(25, 30) - cylinder(21, 30)).rotate(-90, X)\n\
         q = tube - box(30, 14, 30).move(-30, 8, -30)\n\
         result = q.fillet(q.face(min_x=-0.1, max_x=0.1, max_z=-1).edges(), 2)\n",
    );
    assert!(e.contains("twice the radius"), "{e}");
}

/// Review check: the end face x = 0 of a through arc slot (r 21..25) in a disk also lies
/// between coaxial cylinders in a plane through their axis, but the slot is in front of it
/// and solid disk behind it: no tube wall end. The base gave an error; it must not carve the
/// tube-wall round into the disk.
#[test]
fn arc_slot_end_is_no_tube_wall_end() {
    fails(
        "disk = cylinder(40, 10)\n\
         groove = (cylinder(25, 20) - cylinder(21, 20)).move(0, 0, -5)\n\
         arc = groove - box(30, 60, 30).move(-30, -30, -10)\n\
         p = disk - arc\n\
         result = p.face(min_x=-0.1, max_x=0.1, max_y=-1).full_round()\n",
    );
}

/// The end face x = 3 does not hold the tube axis.
#[test]
fn full_round_of_a_face_off_the_axis_fails() {
    let e = fails(
        "tube = (cylinder(25, 14) - cylinder(21, 14)).rotate(-90, X)\n\
         q = tube - box(30, 20, 30).move(-27, -3, -30)\n\
         result = q.face(min_x=2.9, max_x=3.1).full_round()\n",
    );
    assert!(e.contains("no two of its neighbour faces"), "{e}");
}
