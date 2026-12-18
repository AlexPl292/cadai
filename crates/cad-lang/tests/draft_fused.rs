//! T079 acceptance checks: `draft` of the side walls of a fused part (plate with rounded
//! corners + cross lug), the ModelMania 2024 Phase 2 case.
//!
//! Provenance of expected values: analytic, t = tan 5°, hinge (neutral plane) at z = 5.
//! - Plate 5 thick with a convex outline of area A and perimeter P: the drafted section at
//!   depth s = (5 − z)·t below the hinge is the outline offset by s, area A + P·s + π·s²
//!   (Steiner). Volume ∫₀⁵ = 5A + 12.5·P·t + (125/3)·π·t².
//! - Lug r 10 along Y, axis at z = −5, ends y = 0 and 30 drafted with the plate sides: the
//!   part above z = 0 lies inside the drafted plate. Below, with u = z + 5 and length
//!   30 + 2(10 − u)·t: V = 2(30 + 20t)·I0 − 4t·I1, I0 = ∫₋₁₀⁵ √(100 − u²) du
//!   = 2.5·√75 + 50π/6 + 25π, I1 = ∫₋₁₀⁵ u·√(100 − u²) du = −75^1.5 / 3. V = 8100.22988.
//! - Outline 1, `rect(60, 30).fillet2d(8)`: A = 1800 − (4 − π)·64, P = 116 + 16π.
//!   Total 17008.37078. build123d (`RectangleRounded` + `Cylinder`, `BRepOffsetAPI_DraftAngle`
//!   on the side planes) gives 17008.370780983.
//! - Outline 2 (ModelMania 2024 Phase 2), two left R8 corners + a half disc r 15 at x = 60:
//!   A = 1800 − 2(64 − 16π) + 112.5π, P = 118 + 23π. Total 18939.09874.

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn t() -> f64 {
    5f64.to_radians().tan()
}

fn plate_volume(a: f64, p: f64) -> f64 {
    let t = t();
    5.0 * a + 12.5 * p * t + 125.0 / 3.0 * PI * t * t
}

fn lug_volume() -> f64 {
    let t = t();
    let i0 = 2.5 * 75f64.sqrt() + 50.0 * PI / 6.0 + 25.0 * PI;
    let i1 = -(75f64.powf(1.5)) / 3.0;
    2.0 * (30.0 + 20.0 * t) * i0 - 4.0 * t * i1
}

const LUG: &str = "cylinder(10, 30).rotate(-90, X).move(20, 0, -5)";

fn check(outline: &str, want: f64) {
    let src =
        format!("p = extrude({outline}, 5) + {LUG}\nd = p.faces(\"#Z\").draft(5, offset(XY, 5))\n");
    let m = metrics(&src);
    assert!(m.valid, "{src}");
    assert_eq!(m.solids, 1, "{src}");
    assert!(
        (m.volume - want).abs() <= 0.01,
        "got {}, expected {want}",
        m.volume
    );
}

#[test]
fn draft_fused_plate_with_rounded_corners_and_lug() {
    let want = plate_volume(1800.0 - (4.0 - PI) * 64.0, 116.0 + 16.0 * PI) + lug_volume();
    assert!((want - 17008.3708).abs() < 1e-4, "formula: {want}");
    check("rect(60, 30).fillet2d(8)", want);
}

#[test]
fn draft_fused_modelmania_2024_phase2_outline() {
    let a = 1800.0 - 2.0 * (64.0 - 16.0 * PI) + 112.5 * PI;
    let want = plate_volume(a, 118.0 + 23.0 * PI) + lug_volume();
    assert!((want - 18939.0987).abs() < 1e-4, "formula: {want}");
    check(
        "rect(60, 30).fillet2d(8, at=[0, 0]).fillet2d(8, at=[0, 30]) + circle(15, at=[60, 15])",
        want,
    );
}
