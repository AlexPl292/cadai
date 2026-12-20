//! T125 acceptance checks, made to pass by the OCCT patch of T134: a closed pocket rim
//! fillet that crosses the end of an arc face gives a valid solid on both sides.
//!
//! Reproducer: an arch profile on XZ, mirror-symmetric in x, a 7° tapered line into an arc.
//! Side pockets cut one closed rim of 6 edges on each side. Stock OCCT 7.9.3 / 8.0.1 rounds
//! the rim on the side where the arc ends with a loose edge (tolerance ≈ 5): the two stripes
//! that meet at the 7° kink take the wrong root of their trace intersection. On the other
//! side the corners where the arc rim meets the top rim fall back to a fill patch. The patch
//! `third_party/occt/patches/0002-chfi3d-two-corner-periodic-traces.patch` fixes both.
//!
//! These checks run only on the patched build (`CADAI_OCCT=local`); stock OCCT fails them.
//!
//! Volume provenance: oracle OCP 8.0.1 (unpatched) on cadai's STEP export of `p` for the
//! profile with the arc written the other way, build123d `fillet` of the −x rim (6 edges,
//! r = 2), `BRepGProp::VolumeProperties` eps 1e-9. On that side stock OCCT takes the exact
//! path at all 4 corners: valid, faces only planes, cylinders and tori (no fill patch).
//! - `p`: 49576.80474307543 (T125: 49576.80474307907 on the other profile's export).
//! - one rim: 49496.04041285896; the other rim is its mirror image.
//! - both rims: p − 2 × (p − one rim) = 49415.27608264249 (the pockets are 36 apart: no
//!   face that one rim's round changes is touched by the other).

use cad_kernel::{occt, Kernel, OcctKernel};
use cad_lang::eval;

const P: f64 = 49576.80474307543;
const ONE_RIM: f64 = 49496.04041285896;
const BOTH_RIMS: f64 = 49415.27608264249;

const ARC_END_ON_MINUS_X: &str =
    "polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)";
const ARC_END_ON_PLUS_X: &str =
    "polyline([[xb, 0], [-xb, 0], [-24, 40], arc([0, 64], [24, 40]), [xb, 0]], plane=XZ)";

fn model(profile: &str, round: &str) -> String {
    format!(
        "xb = 24 - 40 * tan(7)\n\
         outer = {profile}\n\
         body = extrude(outer, 20, symmetric=true)\n\
         pocket = extrude(rect(80, 60, center=true, plane=XZ).move(0, 0, 40) - rect(36, 80, center=true, plane=XZ).move(0, 0, 40), 12, symmetric=true) & box(80, 12, 25).move(-40, -6, 20)\n\
         p = body - pocket\n\
         rim = p.edges(created_by=pocket) & p.edges(convex=true)\n\
         result = {round}\n"
    )
}

/// True on a patched build whose queue has patch 0002 (only `third_party/occt/7.9.3/patches`).
fn patched() -> bool {
    let info = occt::info();
    let fixed = info.patched && info.version == "7.9.3";
    if !fixed {
        eprintln!("skipped: needs the patched OCCT 7.9.3 (CADAI_OCCT=local), linked {info:?}");
    }
    fixed
}

fn check(profile: &str, round: &str, expected: f64) {
    let src = model(profile, round);
    let m = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{round}: expected a solid: {e}"));
    let shape = m.result();
    assert!(
        OcctKernel.is_valid(shape).expect("validity"),
        "{round}: valid"
    );
    let tol = OcctKernel.max_tolerance(shape).expect("tolerance");
    assert!(tol <= 1e-3, "{round}: largest tolerance {tol}");
    let v = OcctKernel.volume(shape).expect("volume");
    let rel = (v - expected).abs() / expected;
    assert!(
        rel <= 1e-6,
        "{round}: volume {v} vs oracle {expected}: {rel:e}"
    );
}

fn all_three(profile: &str) {
    check(profile, "rim.fillet(2)", BOTH_RIMS);
    check(profile, "(rim & p.edges(max_x=0)).fillet(2)", ONE_RIM);
    check(profile, "(rim & p.edges(min_x=0)).fillet(2)", ONE_RIM);
}

#[test]
fn rims_round_on_both_sides() {
    if patched() {
        all_three(ARC_END_ON_MINUS_X);
    }
}

#[test]
fn rims_round_on_both_sides_with_the_arc_written_the_other_way() {
    if patched() {
        all_three(ARC_END_ON_PLUS_X);
    }
}

#[test]
fn oracle_values_are_consistent() {
    // The pocket volume and the analytic sum: both rims remove twice what one rim removes.
    let both = P - 2.0 * (P - ONE_RIM);
    assert!((both - BOTH_RIMS).abs() < 1e-6, "{both}");
    if patched() {
        let m = eval(&OcctKernel, &model(ARC_END_ON_MINUS_X, "p")).expect("p");
        let v = OcctKernel.volume(m.result()).expect("volume");
        assert!((v - P).abs() / P <= 1e-9, "p volume {v} vs oracle {P}");
    }
}
