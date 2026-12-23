//! T254 acceptance checks: `hull(..., plane=P)` places items drawn on the default plane XY
//! in the coordinates of P, as it places points.
//!
//! Provenance of expected values: analytic, no CAD kernel.
//! - belt of two disks r1 ≥ r2 with centres at distance d: β = asin((r1 − r2)/d),
//!   A = (r1 + r2)·d·cos β + ½·r1²·(π + 2β) + ½·r2²·(π − 2β) (header of `tests/hull.rs`).
//! - XZ has local x = X and local y = normal × x = (0, −1, 0) × (1, 0, 0) = +Z; a profile
//!   extruded by h goes along the normal −Y. YZ has local x = Y and local y = Z.
//! - rect(15, 24, at=[-27.5, 12]) spans x −35..−20, y 0..24; circle(10, at=[-40, 12]) is the
//!   disk C = (−40, 12), r = 10, x −50..−30. The hull is the rectangle plus H, the hull of the
//!   disk and the left corners A = (−35, 0), B = (−35, 24), without the part of H inside the
//!   rectangle. That part is only the disk segment right of x = −35 (inside the rectangle), so
//!   the area is 360 + triangle CAB + two tangent triangles + the disk sector outside them:
//!   - triangle CAB: ½·24·5 = 60.
//!   - |CA| = |CB| = 13; tangent length √(13² − 10²) = √69; each right triangle (C, corner,
//!     tangent point) is ½·10·√69, angle acos(10/13) at C.
//!   - angle ACB = 2·atan2(12, 5); the sector angle is 2π − 2·atan2(12, 5) − 2·acos(10/13).
//!
//!   bbox: x −50..−20 (disk left, rectangle right), y 0..24 (rectangle).

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

fn metrics(src: &str) -> Metrics {
    let m = match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    assert!(m.valid, "invalid result for {src:?}");
    assert_eq!(m.solids, 1, "{src:?}");
    m
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn close(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "{what}: got {got}, expected {want}"
    );
}

fn belt(r1: f64, r2: f64, d: f64) -> f64 {
    let beta = ((r1 - r2) / d).asin();
    (r1 + r2) * d * beta.cos()
        + 0.5 * r1 * r1 * (PI + 2.0 * beta)
        + 0.5 * r2 * r2 * (PI - 2.0 * beta)
}

#[test]
fn circles_on_the_default_plane_are_placed_on_xz() {
    let m = metrics("result = extrude(hull([circle(20), circle(8, at=[80, 0])], plane=XZ), 10)\n");
    close(m.volume, 10.0 * belt(20.0, 8.0, 80.0), "volume");
    close(m.bbox.min[0], -20.0, "x min");
    close(m.bbox.max[0], 88.0, "x max");
    close(m.bbox.min[2], -20.0, "z min");
    close(m.bbox.max[2], 20.0, "z max");
    close(m.bbox.max[1] - m.bbox.min[1], 10.0, "y extent");
}

#[test]
fn circles_on_the_default_plane_are_placed_on_an_offset_plane() {
    let m = metrics(
        "result = extrude(hull([circle(20), circle(8, at=[80, 0])], plane=XY.offset(15)), 10)\n",
    );
    close(m.volume, 10.0 * belt(20.0, 8.0, 80.0), "volume");
    close(m.bbox.min[2], 15.0, "z min");
}

#[test]
fn a_circle_and_a_point_on_yz() {
    let a = metrics("result = extrude(hull([circle(10), [40, 0]], plane=YZ), 1)\n");
    let b = metrics("result = extrude(hull([circle(10, plane=YZ), [40, 0]]), 1)\n");
    close(a.volume, belt(10.0, 0.0, 40.0), "volume");
    close(b.volume, belt(10.0, 0.0, 40.0), "volume of the reference");
    for i in 0..3 {
        close(a.bbox.min[i], b.bbox.min[i], "bbox min");
        close(a.bbox.max[i], b.bbox.max[i], "bbox max");
    }
}

#[test]
fn rect_and_circle_on_the_default_plane_are_placed_on_xz() {
    let src = "result = extrude(hull([rect(15, 24, at=[-27.5, 12]), circle(10, at=[-40, 12])], \
               plane=XZ), 1)\n";
    let m = metrics(src);
    let sector = 2.0 * PI - 2.0 * 12f64.atan2(5.0) - 2.0 * (10.0f64 / 13.0).acos();
    let want = 360.0 + 60.0 + 10.0 * 69f64.sqrt() + 50.0 * sector;
    close(m.volume, want, "area");
    close(m.bbox.min[0], -50.0, "x min");
    close(m.bbox.max[0], -20.0, "x max");
    close(m.bbox.min[2], 0.0, "z min");
    close(m.bbox.max[2], 24.0, "z max");
}

#[test]
fn polygon_and_slot_on_the_default_plane_are_placed_on_xz() {
    // Same hull as on XY, turned onto XZ: equal area, the XY bbox's y range becomes z.
    for items in [
        "polygon([[0, 0], [10, 0], [0, 10]]), circle(5, at=[40, 0])",
        "slot(30, 10), circle(5, at=[40, 0])",
    ] {
        let xy = metrics(&format!("result = extrude(hull([{items}]), 1)\n"));
        let xz = metrics(&format!("result = extrude(hull([{items}], plane=XZ), 1)\n"));
        close(xz.volume, xy.volume, items);
        close(xz.bbox.min[0], xy.bbox.min[0], items);
        close(xz.bbox.max[0], xy.bbox.max[0], items);
        close(xz.bbox.min[2], xy.bbox.min[1], items);
        close(xz.bbox.max[2], xy.bbox.max[1], items);
    }
}

#[test]
fn a_profile_on_a_third_plane_is_the_plane_error() {
    let e = err("result = hull([circle(10, plane=YZ), circle(5, at=[30, 0])], plane=XZ)\n");
    // At the first item: `result = hull([` is 15 characters.
    assert_eq!((e.line, e.col), (1, 16), "{e}");
    assert!(
        e.message.contains("is on the plane") && e.message.contains("but the hull is on"),
        "{e}"
    );
    // YZ has the normal X, XZ the normal −Y.
    assert!(e.message.contains("normal [1, 0, 0]"), "{e}");
    assert!(e.message.contains("normal [0, -1, 0]"), "{e}");
}

fn hull_entry(ebnf: &str) -> String {
    let start = ebnf.find("     hull(items").expect("hull entry");
    ebnf[start..]
        .lines()
        .enumerate()
        .take_while(|(k, l)| *k == 0 || l.starts_with("       "))
        .map(|(_, l)| format!("{l}\n"))
        .collect()
}

const EXAMPLE: &str = "hull([circle(20), circle(8, at=[80, 0])], plane=XZ)";

#[test]
fn docs_state_the_placement() {
    let entry = hull_entry(include_str!("../../../grammar/cad.ebnf")).replace("\n       ", " ");
    assert!(entry.contains(EXAMPLE), "no {EXAMPLE:?} in:\n{entry}");
    assert!(entry.contains("default plane"), "{entry}");
    let skill = include_str!("../../../skills/cadai-modeling/SKILL.md");
    let line = skill
        .lines()
        .find(|l| l.starts_with("- Profiles"))
        .expect("profile line");
    assert!(line.contains(EXAMPLE), "{line}");
}
