//! T237 acceptance checks: a cut on a part fused from a `cylinder` and plates whose arcs lie
//! on the cylinder and cross its seam succeeds, in either cut order.
//!
//! Provenance of expected values (analytic, issue #237):
//! - Ring: π(30² − 25²)·20 = 17278.760.
//! - Each 30×12 lug at x −50..−20 outside r = 30 has area
//!   360 − (6·√864 + 900·asin(0.2) − 240) = 242.41461; four lugs (two plates, two lugs each),
//!   5 thick: 4848.292.
//! - The two Ø8 holes through the plates (both lugs at −37.5 lie fully outside r = 30):
//!   2·π·4²·5 = 502.655.
//! - Total 21624.396966. The build123d oracle (OCP, OCCT 8.0.1) gives 21624.396966335 on its
//!   own construction and on cadai's STEP of `b`.
//! - ModelMania 2015 reduction (hull lugs): V(b) = 64266.134 from the build123d oracle on
//!   cadai's STEP of `b` (T236, `cut_overlap.rs`); the Ø10 hole removes 2·π·5²·5 and the Ø50
//!   bore π·25²·20, both fully inside `b`: 64266.134 − 40055.306 = 24210.828.

use std::f64::consts::PI;

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const LUG: &str = "lug = rect(30, 12, at=[-35, 0])\n";
const PLATE_PROFILE: &str = "p = extrude(circle(30) + lug + lug.rotate(180), 5)\n";
const PLATE_SOLIDS: &str = "p = cylinder(30, 5) + extrude(lug + lug.rotate(180), 5)\n";
const FUSE: &str = "b = cylinder(30, 20) + p + p.move(0, 0, 15)\n";
const BORE_HOLE: &str = "result = b - cylinder(25, 20) - cylinder(4, 20).move(-37.5, 0, 0)";
const HOLE_BORE: &str = "result = b - cylinder(4, 20).move(-37.5, 0, 0) - cylinder(25, 20)";

const RING_HULL: &str = "\
lug = hull([circle(8, at=[-37.5, 0]), circle(8 + 27.5 * sin(15), at=[-10, 0])])
p = extrude(fillet2d(circle(30) + lug + lug.rotate(120) + lug.rotate(240), 8), 5)
b = cylinder(30, 20) + p + p.move(0, 0, 15)
result = b - cylinder(5, 20).move(-37.5, 0, 0) - cylinder(25, 20)";

fn expected() -> f64 {
    let ring = PI * (30.0f64.powi(2) - 25.0f64.powi(2)) * 20.0;
    let lug = 360.0 - (6.0 * 864.0f64.sqrt() + 900.0 * 0.2f64.asin() - 240.0);
    let holes = 2.0 * PI * 4.0f64.powi(2) * 5.0;
    ring + 4.0 * lug * 5.0 - holes
}

fn assert_valid_volume(src: &str, want: f64) {
    let m = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    let k = OcctKernel;
    let r = m.result();
    assert!(k.is_valid(r).unwrap(), "invalid result for {src:?}");
    assert_eq!(k.metrics(r).unwrap().solids, 1, "solids of {src:?}");
    let v = k.volume(r).unwrap();
    assert!(
        (v - want).abs() <= 1e-6 * want,
        "volume {v}, expected {want} for {src:?}"
    );
}

#[test]
fn the_analytic_value_matches_the_oracle() {
    assert!((expected() - 21624.396966).abs() < 1e-5, "{}", expected());
}

#[test]
fn profile_plates_bore_then_hole() {
    assert_valid_volume(
        &format!("{LUG}{PLATE_PROFILE}{FUSE}{BORE_HOLE}"),
        expected(),
    );
}

#[test]
fn profile_plates_hole_then_bore() {
    assert_valid_volume(
        &format!("{LUG}{PLATE_PROFILE}{FUSE}{HOLE_BORE}"),
        expected(),
    );
}

#[test]
fn solid_plates_bore_then_hole() {
    assert_valid_volume(&format!("{LUG}{PLATE_SOLIDS}{FUSE}{BORE_HOLE}"), expected());
}

#[test]
fn solid_plates_hole_then_bore() {
    assert_valid_volume(&format!("{LUG}{PLATE_SOLIDS}{FUSE}{HOLE_BORE}"), expected());
}

/// A valid solid must have V(b) − 40055.306; an honest error is allowed (issue #237).
#[test]
fn modelmania_2015_reduction_is_right_or_an_error() {
    let k = OcctKernel;
    let Ok(m) = eval(&k, RING_HULL) else {
        return;
    };
    let removed = 2.0 * PI * 5.0f64.powi(2) * 5.0 + PI * 25.0f64.powi(2) * 20.0;
    assert_valid_volume(RING_HULL, 64266.134 - removed);
    assert!(k.is_valid(m.result()).unwrap());
}
