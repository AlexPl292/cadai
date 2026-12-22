//! T229 acceptance checks: a profile boolean never fills a hole silently.
//!
//! Provenance of expected values: shapely (no OCCT code), `oracle/profile_boolean_holes.py`:
//! circles as polygons with 4 · 20000 sides; 5000 and 20000 sides per quarter agree to a
//! relative 2e-8. The heights are 1, so each volume is the area of the profile.

use cad_kernel::{testing, Kernel, OcctKernel};
use cad_lang::eval;

/// The hole r 2 touches the circle r 3 inside at (-2, -6); the last circle adds no area.
const HOLE_R2: [&str; 6] = [
    "circle(3, at=[-2, -5])",
    "+ circle(2, at=[0, 0])",
    "+ circle(4, at=[-6, 0])",
    "+ circle(4, at=[0, 5])",
    "- circle(2, at=[-2, -4])",
    "+ circle(2, at=[-6, 2])",
];
const HOLE_R2_AREA: f64 = 125.373512;

/// The hole r 1 touches the circle r 5 inside at (-3, -6).
const HOLE_R1: [&str; 5] = [
    "circle(5, at=[-3, -1])",
    "+ circle(5, at=[5, 4])",
    "- circle(1, at=[-3, -5])",
    "+ circle(5, at=[7, -1])",
    "+ circle(5, at=[-3, 9])",
];
const HOLE_R1_AREA: f64 = 281.082184;

/// `profile` extruded by 1 is one valid solid of the volume `area`.
fn assert_profile(profile: &str, area: f64) {
    let src = format!("result = extrude({profile}, 1)\n");
    let model = match eval(&OcctKernel, &src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    let m = OcctKernel.metrics(model.result()).unwrap();
    assert!(m.valid, "invalid result for {profile}");
    assert_eq!(m.solids, 1, "{profile}");
    assert!(
        (m.volume - area).abs() <= 1e-6 * area,
        "{profile}: got {}, expected {area}",
        m.volume
    );
}

#[test]
fn hole_r2_of_the_issue_stays() {
    assert_profile(&HOLE_R2.join(" "), HOLE_R2_AREA);
}

#[test]
fn hole_r1_of_the_issue_stays() {
    assert_profile(&HOLE_R1.join(" "), HOLE_R1_AREA);
}

/// The same profiles on a plane whose normal is −Y, and mirrored (a left-handed plane).
#[test]
fn holes_stay_on_another_plane_and_mirrored() {
    for (items, area) in [(&HOLE_R2[..], HOLE_R2_AREA), (&HOLE_R1[..], HOLE_R1_AREA)] {
        let on_xz: Vec<String> = items
            .iter()
            .map(|p| p.replace("at=", "plane=XZ, at="))
            .collect();
        assert_profile(&on_xz.join(" "), area);
        let mirrored: Vec<String> = items
            .iter()
            .map(|p| p.replace(")", ").mirror(YZ)"))
            .collect();
        assert_profile(&mirrored.join(" "), area);
    }
}

/// With every merge and repair forced to change the area, the boolean is an error at its
/// statement, not a profile with another area.
#[test]
fn merge_that_changes_the_area_is_an_error() {
    testing::inject_profile_area_change(1);
    let src = "t = circle(5) - circle(1, at=[1, 0])\nresult = extrude(t, 1)\n";
    let e = match eval(&OcctKernel, src) {
        Ok(_) => panic!("a profile with another area came back as a success"),
        Err(e) => e,
    };
    assert_eq!(e.line, 1, "{e}");
    assert!(e.to_string().contains("area"), "{e}");
    assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
    // The hook is spent: the same program works, with the area 25π − π.
    assert_profile(
        "circle(5) - circle(1, at=[1, 0])",
        24.0 * std::f64::consts::PI,
    );
}
