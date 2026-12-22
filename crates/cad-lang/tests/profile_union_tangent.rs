//! T224 acceptance checks: a union of profiles whose outlines touch at a tangent point does
//! not depend on the order of the operands.
//!
//! Provenance of expected values: shapely (no OCCT code), `oracle/profile_union_tangent.py`:
//! circles as polygons with 4 · 64000 sides; 16000 and 64000 sides per quarter agree to a
//! relative 5e-9. The heights are 1, so each volume is the area of the profile.

use cad_kernel::{testing, Kernel, Metrics, OcctKernel};
use cad_lang::eval;

/// The profiles of the issue: the circle r 1 touches the rect side y = 2 at (-1, 2) and the
/// circle r 3 at (-1, 4).
const FIVE: [&str; 5] = [
    "circle(1, at=[-1, 3])",
    "circle(5, at=[4, 3])",
    "rect(10, 6, at=[-5, -1])",
    "circle(5, at=[0, 9])",
    "circle(3, at=[-1, 7])",
];
const FIVE_AREA: f64 = 204.897517;

fn metrics(src: &str) -> Metrics {
    let model = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    let m = OcctKernel.metrics(model.result()).unwrap();
    assert!(m.valid, "invalid result for {src:?}");
    m
}

/// `profile` extruded by 1 has `solids` solids and the volume `area`.
fn assert_profile(profile: &str, solids: usize, area: f64) {
    let m = metrics(&format!("result = extrude({profile}, 1)\n"));
    assert_eq!(m.solids as usize, solids, "{profile}");
    assert!(
        (m.volume - area).abs() <= 1e-6 * area,
        "{profile}: got {}, expected {area}",
        m.volume
    );
}

/// Every order of `items`.
fn orders(items: &[&'static str]) -> Vec<Vec<&'static str>> {
    if items.is_empty() {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for i in 0..items.len() {
        let mut rest = items.to_vec();
        let first = rest.remove(i);
        for mut tail in orders(&rest) {
            tail.insert(0, first);
            out.push(tail);
        }
    }
    out
}

#[test]
fn union_of_the_issue_is_one_valid_solid() {
    assert_profile(&FIVE.join(" + "), 1, FIVE_AREA);
}

#[test]
fn every_order_gives_the_same_volume() {
    let all = orders(&FIVE);
    assert_eq!(all.len(), 120);
    // The reverse order of the issue is one of them.
    assert!(all.iter().any(|o| o.iter().eq(FIVE.iter().rev())));
    for order in all {
        assert_profile(&order.join(" + "), 1, FIVE_AREA);
    }
}

#[test]
fn group_gives_the_same_volume() {
    assert_profile(&format!("group([{}])", FIVE.join(", ")), 1, FIVE_AREA);
}

#[test]
fn union_on_another_plane_and_mirrored() {
    let on_xz: Vec<String> = FIVE
        .iter()
        .map(|p| p.replace("at=", "plane=XZ, at="))
        .collect();
    assert_profile(&on_xz.join(" + "), 1, FIVE_AREA);
    let mirrored: Vec<String> = FIVE.iter().map(|p| format!("{p}.mirror(YZ)")).collect();
    assert_profile(&mirrored.join(" + "), 1, FIVE_AREA);
}

#[test]
fn circle_in_a_notch_that_touches_its_outline() {
    assert_profile(
        "rect(4, 4, at=[2, -3]) + circle(5, at=[0, 0]) - circle(1, at=[4, 0]) \
         + circle(3, at=[0, -2])",
        1,
        77.807033,
    );
}

/// Analytic, equal to shapely: the disk r 5 without the square 6 and without the disk at
/// (4, -5) is one region; the disk at (-6, -5) touches it in one point only, so it is a second
/// one; the disk at (-4, -5) lies in the first. The area is 25π − 36 − π + π.
#[test]
fn several_regions_with_a_tangent_contact() {
    assert_profile(
        "circle(5, at=[0, -5]) - circle(1, at=[4, -5]) + circle(1, at=[-6, -5]) \
         - rect(6, 6, at=[0, -5]) + circle(1, at=[-4, -5])",
        2,
        42.539816,
    );
}

/// With the repair switched off, the union of the issue is an error, not an invalid profile.
#[test]
fn union_that_cannot_be_repaired_is_an_error() {
    testing::inject_unsplit_profile(1);
    let src = format!("t = {}\nresult = extrude(t, 1)\n", FIVE.join(" + "));
    let e = match eval(&OcctKernel, &src) {
        Ok(_) => panic!("an invalid profile came back as a success"),
        Err(e) => e,
    };
    assert_eq!(e.line, 1, "{e}");
    assert!(e.to_string().contains("BRepCheck_Analyzer"), "{e}");
    assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
}
