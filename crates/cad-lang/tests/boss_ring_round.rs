//! T253 acceptance checks: a concave round where a plate meets a boss and the plate sides run
//! tangent into the boss wall (ModelMania 2008 hub junction). OCCT's fillet fails there at
//! every radius (a tangent junction at each plate side). `fillet` builds the round as the
//! solid of revolution of the R corner section about the boss axis, clipped by the plate's
//! outline extruded along the axis, and adds it to the part.
//!
//! Provenance (boss R = 17.5, round r = 4, plate = hull of circle(17.5) and circle(12) at
//! (100, 0)):
//! - Hull area: R²(π + 2α)/2 + 12²(π − 2α)/2 + (R + 12)·100·cos α, sin α = (R − 12)/100.
//!   Body = π R² h_hub + t (hull − π R²).
//! - Ring: a point at radius ρ ∈ [R, R + r] is inside the hull for an angle range of
//!   2(β − acos(R/ρ)), β = π/2 − α (each side line is tangent to the boss at angle β from
//!   the X axis). The section height at ρ is h(ρ) = r − √(r² − (R + r − ρ)²).
//!   V_ring = ∫_R^{R+r} 2(β − acos(R/ρ)) ρ h(ρ) dρ = 155.41558338149144 (scipy `quad`,
//!   error estimate 3e-12). The 2008 top ring is clipped at the hub top (3 above the plate):
//!   h → min(h, 3), 153.26774166499584.
//! - Cross-check: build123d builds the same construction (`tests/oracle/boss_ring_round.py`,
//!   `oracle/measure.py`): rings 310.8307866522214 (two rings, 1.2e-6 from 2·V_ring), body
//!   + rings 65791.3451841251 (case a), 65635.92978020167 (top), 66966.47159665286 (2008).
//! - Narrowed plate (hull circle 17.325 at the boss, a clear angle; no tangent junction): the
//!   plain OCCT fillet works there on the base commit. build123d `fillet` of the same four
//!   edges: 65612.85857307578. 1e-5: the OCCT versions of oracle and cadai differ in blend
//!   patches by ~3e-6 (T248).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const RING: f64 = 155.41558338149144;
const RING_CLIPPED_AT_3: f64 = 153.26774166499584;

fn hull_area() -> f64 {
    let (r1, r2, d) = (17.5_f64, 12.0_f64, 100.0_f64);
    let a = ((r1 - r2) / d).asin();
    let pi = std::f64::consts::PI;
    r1 * r1 * (pi + 2.0 * a) / 2.0 + r2 * r2 * (pi - 2.0 * a) / 2.0 + (r1 + r2) * d * a.cos()
}

fn body_volume(hub_height: f64, plate_thickness: f64) -> f64 {
    let disk = std::f64::consts::PI * 17.5 * 17.5;
    disk * hub_height + plate_thickness * (hull_area() - disk)
}

/// Plate of thickness `t` at height `z0` on a hub `hub_h` high; the boss circle of the hull
/// has radius `boss` (17.5: tangent sides); `select` is the edge range of the fillet.
fn model(boss: &str, t: f64, z0: f64, hub_h: f64, select: &str) -> String {
    format!(
        "plate = extrude(hull([circle({boss}), circle(12, at=[100, 0])]), {t}).move(0, 0, {z0})\n\
         hub = cylinder(17.5, {hub_h})\n\
         body = hub + plate\n\
         result = body.edges(radius=17.5, {select}).fillet(4)\n"
    )
}

/// The volume of the single valid solid `src` gives (largest tolerance ≤ 1e-3).
fn solid_volume(src: &str) -> f64 {
    let m = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected a solid for {src:?}, got: {e}"),
    };
    let k = OcctKernel;
    let s = m.result();
    assert!(k.is_valid(s).unwrap(), "valid");
    assert_eq!(k.solids(s).unwrap().len(), 1, "one solid");
    let tol = k.max_tolerance(s).unwrap();
    assert!(tol <= 1e-3, "largest tolerance {tol}");
    k.volume(s).unwrap()
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

fn assert_close(v: f64, expected: f64, rel: f64) {
    assert!(
        (v - expected).abs() <= rel * expected,
        "volume {v} vs {expected} (rel {})",
        (v - expected).abs() / expected
    );
}

#[test]
fn both_rings_round_a_plate_tangent_to_the_boss() {
    let src = model("17.5", 10.0, 10.0, 40.0, "min_z=9.9, max_z=20.1");
    let expected = body_volume(40.0, 10.0) + 2.0 * RING;
    assert_close(solid_volume(&src), expected, 1e-6);
}

#[test]
fn the_top_ring_alone_rounds_too() {
    let src = model("17.5", 10.0, 10.0, 40.0, "min_z=19.9, max_z=20.1");
    let expected = body_volume(40.0, 10.0) + RING;
    assert_close(solid_volume(&src), expected, 1e-6);
}

/// ModelMania 2008 numbers: the hub wall above the plate is 3 high, lower than R4. The top
/// ring is cut flush with the hub top.
#[test]
fn the_2008_hub_ring_is_cut_flush_with_the_hub_top() {
    let src = model("17.5", 14.0, 13.0, 30.0, "min_z=12.9, max_z=27.1");
    let expected = body_volume(30.0, 14.0) + RING + RING_CLIPPED_AT_3;
    assert_close(solid_volume(&src), expected, 1e-6);
}

/// The plate turned 5° about X: its top face is not square to the boss axis. No ring;
/// the error names the tangent junction (as on the base commit).
#[test]
fn a_tilted_plate_keeps_the_junction_error() {
    let src = "plate = extrude(hull([circle(17.5), circle(12, at=[100, 0])]), 10).move(0, 0, 10).rotate(5, axis=X)\n\
               hub = cylinder(17.5, 40)\n\
               body = hub + plate\n\
               result = body.edges(radius=17.5, min_z=9.9, max_z=20.1).fillet(4)\n";
    let e = err(src);
    assert!(
        e.message.contains("tangent junction"),
        "names the tangent junction: {e}"
    );
}

/// Only one of the two edges between the plate top and the boss wall: a ring would round
/// the other one too. The error stays (as on the base commit).
#[test]
fn half_of_the_junction_arc_keeps_the_junction_error() {
    let src = model("17.5", 10.0, 10.0, 40.0, "min_z=19.9, max_z=20.1, min_y=0");
    let e = err(&src);
    assert!(
        e.message.contains("tangent junction"),
        "names the tangent junction: {e}"
    );
}

/// A collar R19 × 3 on the hub 2 above the plate top: the ring would overlap it (its
/// underside faces the plate, so it does not cut the ring). The ring is discarded and the
/// error stays (as on the base commit).
#[test]
fn a_ring_that_overlaps_a_collar_is_discarded() {
    let src = "plate = extrude(hull([circle(17.5), circle(12, at=[100, 0])]), 10).move(0, 0, 10)\n\
               hub = cylinder(17.5, 40) + cylinder(19, 3).move(0, 0, 22)\n\
               body = hub + plate\n\
               result = body.edges(radius=17.5, min_z=19.9, max_z=20.1).fillet(4)\n";
    let e = err(src);
    assert!(
        e.message.contains("tangent junction"),
        "names the tangent junction: {e}"
    );
}

/// The plate 1% of the boss radius narrower at the boss: a clear angle, no junction. The
/// plain fillet works, as on the base commit.
#[test]
fn a_plate_at_a_clear_angle_rounds_as_before() {
    let src = model("17.325", 10.0, 10.0, 40.0, "min_z=9.9, max_z=20.1");
    assert_close(solid_volume(&src), 65612.85857307578, 1e-5);
}
