//! T159 acceptance checks: the T125 pocket rim rounds across a 2° and a 4° kink on the patched
//! build; at 15° the failure is diagnosed.
//!
//! Reproducer (`rim_kink_fillet.rs`, `rim_arc_end_fillet.rs`): an arch profile on XZ,
//! mirror-symmetric in x, a tapered line into an arc of radius 24; side pockets cut one closed
//! rim of 6 edges on each side; r = 2. Stock OCCT treats a kink under 0.1 rad as smooth and
//! runs one stripe across it (largest tolerance 0.0733 at 2°, 0.1466 at 4°). Patch
//! `third_party/occt/7.9.3/patches/0003-chfi3d-shallow-kink-corners.patch` fixes that and the
//! corner curve on the side where the arc ends.
//!
//! No oracle value: stock OCP 8.0.1 (build123d's) runs one stripe across the kink on both
//! sides at 2° and 4° (T159 Research), so it has no exact side. The checks use the model's
//! mirror symmetry (one rim on −x = one rim on +x), the independence of the two rims (the
//! pockets are 36 apart: both rims remove what the two single rims remove) and validity.
//!
//! 15°: no rolling ball of r = 2 fits (analytic, T159 Research). The pocket floor z = 20 is
//! 0.641 wide (taper at x = −(xb + (24 − xb) / 2) = −18.641, back wall at x = −18); floor and
//! taper meet at 75°, so the ball touches the floor 2 / tan(37.5°) = 2.607 from the edge. The
//! largest radius is 0.641 · tan(37.5°) = 0.4918.

use cad_kernel::{occt, Kernel, OcctKernel};
use cad_lang::eval;

const ARC_END_ON_MINUS_X: &str =
    "polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)";
const ARC_END_ON_PLUS_X: &str =
    "polyline([[xb, 0], [-xb, 0], [-24, 40], arc([0, 64], [24, 40]), [xb, 0]], plane=XZ)";

fn model(taper: &str, profile: &str, round: &str) -> String {
    format!(
        "xb = 24 - 40 * tan({taper})\n\
         outer = {profile}\n\
         body = extrude(outer, 20, symmetric=true)\n\
         pocket = extrude(rect(80, 60, center=true, plane=XZ).move(0, 0, 40) - rect(36, 80, center=true, plane=XZ).move(0, 0, 40), 12, symmetric=true) & box(80, 12, 25).move(-40, -6, 20)\n\
         p = body - pocket\n\
         rim = p.edges(created_by=pocket) & p.edges(convex=true)\n\
         result = {round}\n"
    )
}

/// True on a patched build whose queue has patch 0003 (only `third_party/occt/7.9.3/patches`).
fn patched() -> bool {
    let info = occt::info();
    let fixed = info.patched && info.version == "7.9.3";
    if !fixed {
        eprintln!("skipped: needs the patched OCCT 7.9.3 (CADAI_OCCT=local), linked {info:?}");
    }
    fixed
}

/// Volume of a valid result with largest tolerance ≤ 1e-3.
fn rounded_volume(taper: &str, profile: &str, round: &str) -> f64 {
    let src = model(taper, profile, round);
    let m = eval(&OcctKernel, &src)
        .unwrap_or_else(|e| panic!("{taper}° {round}: expected a solid: {e}"));
    let shape = m.result();
    assert!(
        OcctKernel.is_valid(shape).expect("validity"),
        "{taper}° {round}: valid"
    );
    let tol = OcctKernel.max_tolerance(shape).expect("tolerance");
    assert!(tol <= 1e-3, "{taper}° {round}: largest tolerance {tol}");
    OcctKernel.volume(shape).expect("volume")
}

fn rims_round(taper: &str, profile: &str) {
    let p = {
        let m = eval(&OcctKernel, &model(taper, profile, "p")).expect("p");
        OcctKernel.volume(m.result()).expect("volume")
    };
    let minus = rounded_volume(taper, profile, "(rim & p.edges(max_x=0)).fillet(2)");
    let plus = rounded_volume(taper, profile, "(rim & p.edges(min_x=0)).fillet(2)");
    let both = rounded_volume(taper, profile, "rim.fillet(2)");
    let mirror = (minus - plus).abs() / plus;
    assert!(
        mirror <= 1e-6,
        "{taper}°: −x rim {minus} vs +x rim {plus}: {mirror:e}"
    );
    assert!(minus < p && plus < p, "{taper}°: a round removes material");
    let independent = minus + plus - p;
    let rel = (both - independent).abs() / independent;
    assert!(
        rel <= 1e-6,
        "{taper}°: both rims {both} vs the two single rims {independent}: {rel:e}"
    );
}

#[test]
fn rims_round_across_a_2_degree_kink() {
    if patched() {
        rims_round("2", ARC_END_ON_MINUS_X);
        rims_round("2", ARC_END_ON_PLUS_X);
    }
}

#[test]
fn rims_round_across_a_4_degree_kink() {
    if patched() {
        rims_round("4", ARC_END_ON_MINUS_X);
        rims_round("4", ARC_END_ON_PLUS_X);
    }
}

/// Runs on every build, the patched one included: the fillet error with the largest radius
/// that works.
#[test]
fn rim_across_a_15_degree_kink_gives_the_largest_radius() {
    for profile in [ARC_END_ON_MINUS_X, ARC_END_ON_PLUS_X] {
        let e = match eval(&OcctKernel, &model("15", profile, "rim.fillet(2)")) {
            Ok(_) => panic!("expected an error: no rolling ball of r = 2 fits on the floor"),
            Err(e) => e,
        };
        // The method name of `rim.fillet(2)` on line 7.
        assert_eq!((e.line, e.col), (7, 14), "{e}");
        let text = format!("{} {}", e.message, e.hint);
        let r: f64 = text
            .split("largest radius that works here: R≈")
            .nth(1)
            .and_then(|rest| {
                let end = rest
                    .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                    .unwrap_or(rest.len());
                rest[..end].trim_end_matches('.').parse().ok()
            })
            .unwrap_or_else(|| panic!("largest radius in the error: {e}"));
        assert!(
            r > 0.4 && r <= 0.4918,
            "largest radius {r}, analytic limit 0.4918: {e}"
        );
    }
}
