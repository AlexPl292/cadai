//! T263 acceptance checks: the boss-ring round of T253 (a concave round where the plate sides
//! run tangent into a boss wall, built as a ring about the boss axis clipped to the plate
//! outline) also works when a side misses tangency by a rounding error, as when an agent
//! writes the tangent point with 5 decimals (ModelMania 2008 hub, bench run 2026-12-24-2313).
//!
//! Provenance:
//! - Reproducer B at exact tangency (eps = 0): body π·17.5²·30 + (3500 − π·17.5²/2)·14 =
//!   71128.59325372311; top ring (z 17..21) and bottom ring cut flush at the hub bottom
//!   (height 3), each ∫ over ρ ∈ [17.5, 21.5] of min(h(ρ), cap)·ρ·2·asin(17.5/ρ) dρ with
//!   h(ρ) = 4 − √(16 − (21.5 − ρ)²): 162.36628976454574 + 160.13725455340932 (midpoint
//!   quadrature, 2e5 steps), total 71451.09679804106. build123d builds the same construction
//!   (`tests/oracle/boss_ring_near_tangent.py`, T263_CASE=b, `oracle/measure.py`):
//!   71451.09679742837, rings 322.50354673481854.
//! - With the side at y = 17.5 + eps the part grows by the strip 100 × eps × 14 = 1400·eps
//!   (the strip lies outside the hub circle); the rings change by less than 4·eps·(section
//!   area 4²(1 − π/4)) < 1e-6 of the total for |eps| ≤ 1e-4. Expected: 71451.09679804106 +
//!   1400·eps, within 1e-6 relative.
//! - Reproducer C (the session's profile, tangent point written with 5 decimals): the same
//!   construction on the full-precision profile (tangent point (−2.601595128811695,
//!   17.305539656010247), R175 centre on the line from the axis through it, 192.5 out), in
//!   build123d (T263_CASE=c): 91544.55427304935, rings 342.9970839539204. Cross-check of the
//!   rings by midpoint quadrature (4e5 steps) of min(h(ρ), cap)·ρ·Δφ(ρ), Δφ between the
//!   side y = −17.5 (φ = −asin(17.5/ρ)) and the R175 circle (φ = γ − acos((ρ² + 192.5² −
//!   175²)/(2ρ·192.5)), γ the tangent point's angle): 172.66913905199794 + 170.32795019319573
//!   = 342.9970892451937 (1.5e-8 relative).
//! - Sides that clearly miss tangency (eps = 1e-2, 0.5): the values of the base commit
//!   4292803 (regression guard: the outcome must not change).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const EXACT_B: f64 = 71451.09679804106;
const ORACLE_C: f64 = 91544.55427304935;

/// Reproducer B: a straight arm whose side `y = 17.5 + eps` runs into the Ø35 hub.
fn b(eps: &str) -> String {
    format!(
        "hub = cylinder(17.5, 30)\n\
         outer = polyline([[0, -17.5], [100, -17.5], [100, 17.5 + {eps}], [0, 17.5 + {eps}]]) + circle(17.5)\n\
         bars = extrude(outer, 14).move(0, 0, 3)\n\
         result = (hub + bars).edges(radius=17.5, min_z=2.5, max_z=17.5).fillet(4)\n"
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

fn assert_close(v: f64, expected: f64, rel: f64) {
    assert!(
        (v - expected).abs() <= rel * expected,
        "volume {v} vs {expected} (rel {})",
        (v - expected).abs() / expected
    );
}

fn near_tangent(eps: &str) {
    let e: f64 = eps.parse().unwrap();
    assert_close(solid_volume(&b(eps)), EXACT_B + 1400.0 * e, 1e-6);
}

#[test]
fn exact_tangency_rounds_as_before() {
    assert_close(solid_volume(&b("0")), EXACT_B, 1e-6);
}

#[test]
fn side_1e9_off_tangency_rounds() {
    near_tangent("1e-9");
}

#[test]
fn side_1e7_off_tangency_rounds() {
    near_tangent("1e-7");
}

#[test]
fn side_1e6_off_tangency_rounds() {
    near_tangent("1e-6");
}

#[test]
fn side_1e5_off_tangency_rounds() {
    near_tangent("1e-5");
}

#[test]
fn side_1e4_off_tangency_rounds() {
    near_tangent("1e-4");
}

/// The side cuts 1e-6 into the hub.
#[test]
fn side_1e6_into_the_hub_rounds() {
    near_tangent("-1e-6");
}

/// The session's profile: the R175 side arc ends at a tangent point written with 5 decimals.
#[test]
fn the_2008_profile_with_a_5_decimal_tangent_point_rounds() {
    let src = "hub = cylinder(17.5, 30)\n\
               outer = polyline([[0, -17.5], [99.84864, -17.5], [99.84864, -5.5], [89.22145, 45.16118], [81.65959, 54.47881], radius_arc([-2.60160, 17.30554], -175)]) + circle(17.5)\n\
               bars = extrude(outer, 14).move(0, 0, 3)\n\
               result = (hub + bars).edges(radius=17.5, min_z=2.5, max_z=17.5).fillet(4)\n";
    assert_close(solid_volume(src), ORACLE_C, 1e-6);
}

/// Sides that clearly miss tangency keep the outcome of the base commit.
#[test]
fn sides_clearly_off_tangency_keep_their_outcome() {
    assert_close(solid_volume(&b("1e-2")), 71465.46104359839, 1e-9);
    assert_close(solid_volume(&b("0.5")), 72165.6924030375, 1e-9);
}
