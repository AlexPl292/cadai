//! T123 acceptance checks: a union next to a 0.001 near-tangency still merges the faces
//! that lie on one plane, so a fillet along that plane works.
//!
//! Reproducer (found in ModelMania 2003 Phase 1): a plate, an obround boss (hull of a
//! circle R20 and two circles of radius r at (0, ±23)) and a hemisphere R35, all with a
//! face on z = 0. At r = 11.999 the boss ends lie 0.001 inside the sphere equator (the gap
//! the tangent-contact hint asks for). The fillet rounds the plate's two edges on z = 0.
//!
//! Volume provenance: `tests/oracle/union_near_tangent.py` (build123d, OCP 8.0.1), measured
//! with `oracle/measure.py` (OCCT Gauss-Kronrod, eps 1e-9):
//! - r = 11.999: body 148064.44267114796, fillet 147928.39842341922
//! - r = 11.9:   body 147731.52715296348, fillet 147595.4829024853
//!
//! Cross-check: the fillet removes 136.04425 at both radii (the plate edges do not depend
//! on r); a straight R3 round of the 71.28 long edge chain removes (1 − π/4)·9 · 71.28 =
//! 137.7, the rest is the round's end at the sphere.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

fn body(boss_r: f64) -> String {
    format!(
        "hub = sphere(35) & box(80, 80, 40).move(-40, -40, 0)\n\
         boss = extrude(hull([circle(20), circle({boss_r}, at=[0, 23]), circle({boss_r}, at=[0, -23])]), 50)\n\
         plate = box(100, 20, 10).move(-80, -40, 0)\n\
         body = plate + boss + hub\n"
    )
}

fn check_volume(src: &str, expected: f64) {
    let model = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected success: {e}"));
    let shape = model.result();
    assert!(OcctKernel.is_valid(shape).expect("validity"), "valid");
    let volume = OcctKernel.metrics(shape).expect("metrics").volume;
    let rel = (volume - expected).abs() / expected;
    assert!(rel <= 1e-6, "volume {volume} vs oracle {expected}: {rel:e}");
}

fn check_body(boss_r: f64, expected: f64) {
    // `face("-Z")` needs exactly one planar face facing −Z: the plate, boss and hub faces
    // on z = 0 are merged into one.
    let src = format!(
        "{}bottom = body.face(\"-Z\")\nresult = body\n",
        body(boss_r)
    );
    check_volume(&src, expected);
}

fn check_fillet(boss_r: f64, expected: f64) {
    let src = format!(
        "{}result = body.edges(max_z=0.01, max_x=-36).fillet(3)\n",
        body(boss_r)
    );
    check_volume(&src, expected);
}

#[test]
fn near_tangent_union_merges_the_bottom_plane() {
    check_body(11.999, 148064.44267114796);
}

#[test]
fn near_tangent_union_takes_a_fillet_along_the_bottom_plane() {
    check_fillet(11.999, 147928.39842341922);
}

#[test]
fn clear_union_merges_the_bottom_plane() {
    check_body(11.9, 147731.52715296348);
}

#[test]
fn clear_union_takes_a_fillet_along_the_bottom_plane() {
    check_fillet(11.9, 147595.4829024853);
}
