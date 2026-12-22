//! T170 acceptance checks: a rim fillet that fails because a face beside an edge is too
//! narrow for the round names that face, not a shallow kink of the part.
//!
//! Model (T125 arch, T159 reproducer): an arch profile on XZ, a tapered line into an arc of
//! radius 24; side pockets cut one closed rim of 6 edges on each side; r = 2.
//!
//! Analytic values at a 15° taper:
//! - xb = 24 − 40 · tan(15°) = 13.282. The taper at z = 20 is at
//!   x = ±(xb + (24 − xb) / 2) = ±18.641; the pocket wall is at x = ±18 (`rect(36, ...)`), so
//!   the pocket floor z = 20 is 0.641 wide.
//! - Floor and taper meet at 75° (bend between the outward normals 105°). A ball of r = 2
//!   tangent to both touches the floor 2 · tan(52.5°) = 2.607 from the edge. The largest
//!   radius is 0.641 / tan(52.5°) = 0.4918.
//! - With `rect(24, ...)` the floor is 18.641 − 12 = 6.641 wide, more than 2.607: the round
//!   fits (patched build only; stock OCCT fails at the 15° kink, T125).

use cad_kernel::{occt, Kernel, OcctKernel};
use cad_lang::eval;

const ARC_END_ON_MINUS_X: &str =
    "polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)";
const ARC_END_ON_PLUS_X: &str =
    "polyline([[xb, 0], [-xb, 0], [-24, 40], arc([0, 64], [24, 40]), [xb, 0]], plane=XZ)";

fn model(profile: &str, inner: &str) -> String {
    format!(
        "xb = 24 - 40 * tan(15)\n\
         outer = {profile}\n\
         body = extrude(outer, 20, symmetric=true)\n\
         pocket = extrude(rect(80, 60, center=true, plane=XZ).move(0, 0, 40) - rect({inner}, 80, center=true, plane=XZ).move(0, 0, 40), 12, symmetric=true) & box(80, 12, 25).move(-40, -6, 20)\n\
         p = body - pocket\n\
         rim = p.edges(created_by=pocket) & p.edges(convex=true)\n\
         result = rim.fillet(2)\n"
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

fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .filter_map(|t| t.trim_end_matches('.').parse().ok())
        .collect()
}

/// Runs on every build: the floor limit does not depend on the OCCT patches.
#[test]
fn narrow_floor_is_named_not_the_kink() {
    for profile in [ARC_END_ON_MINUS_X, ARC_END_ON_PLUS_X] {
        let e = match eval(&OcctKernel, &model(profile, "36")) {
            Ok(_) => panic!("expected an error: no rolling ball of r = 2 fits on the floor"),
            Err(e) => e,
        };
        // The method name of `rim.fillet(2)` on line 7.
        assert_eq!((e.line, e.col), (7, 14), "{e}");
        // T201: lists of more than 2 items follow the hint.
        let nums = numbers(&e.to_string());
        let width = nums.iter().any(|v| (v - 0.641).abs() <= 0.001);
        let edge = e.to_string().contains("18.641, 0, 20)");
        assert!(width || edge, "names the 0.641 wide floor or its edge: {e}");
        assert!(
            e.message.contains("narrow"),
            "says a face is too narrow: {e}"
        );
        assert!(
            !e.message.contains("kink"),
            "does not blame a kink of the part: {e}"
        );
        assert!(
            !e.hint.contains("fillet2d") && !e.hint.contains("kink"),
            "no hint to round the kink in the profile: {e}"
        );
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

/// A floor wider than the 2.607 the round needs: no false alarm on the patched build.
#[test]
fn wide_floor_rounds_on_the_patched_build() {
    if !patched() {
        return;
    }
    for profile in [ARC_END_ON_MINUS_X, ARC_END_ON_PLUS_X] {
        let m = eval(&OcctKernel, &model(profile, "24"))
            .unwrap_or_else(|e| panic!("expected a solid: {e}"));
        assert!(OcctKernel.is_valid(m.result()).expect("validity"), "valid");
    }
}
