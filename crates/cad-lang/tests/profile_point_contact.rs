//! T288 acceptance checks: a profile difference that leaves regions meeting only at a point
//! gets one warning at its `-`; the eval still succeeds with the same solid.
//!
//! Reproducer S (ModelMania 2018 P2, bench run 2026-12-27-0936): the circle r 5 at (0, 5) is
//! tangent to the polygon's bottom edge y = 0 at (0, 0). It cuts the 8 × 20 polygon across
//! (it crosses x = ±4 at y = 5 ± 3), so 3 regions are left: the top one and two cusped
//! slivers that meet at (0, 0).
//!
//! Provenance of expected values (analytic):
//! - sliver area: ∫₀⁴ (5 − √(25 − x²)) dx = 20 − (6 + 12.5·asin(0.8)) = 14 − 12.5·asin(0.8) = 2.40881.
//!   (∫₀⁴ √(25 − x²) dx = (4·3 + 25·asin(0.8)) / 2 = 6 + 12.5·asin(0.8).)
//! - circle area inside the polygon: 25π − 2·(25·acos(0.8) − 4·3); the region total is
//!   160 minus that = 89.6352, the top region 89.6352 − 2·2.40881 = 84.8176.
//! - volume of `extrude(u, 10)`: 10 · 89.6352 = 896.352.

use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

const K: OcctKernel = OcctKernel;

const U: &str = "u = polygon([[-4, 0], [4, 0], [4, 20], [-4, 20]]) - circle(5, at=[0, 5])\n";

/// Column of `-` in line 1 of `U`: `awk '{print index($0, " - ") + 1}'` prints 51.
const MINUS_COL: usize = 51;

/// Analytic: 10 · (160 − 25π + 2·(25·acos(0.8) − 12)).
const S_VOLUME: f64 = 896.3523909991937;

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&K, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

/// The warnings of `m` about regions that meet at a point.
fn point_warnings(m: &Model<OcctShape>) -> Vec<&LangError> {
    m.warnings
        .iter()
        .filter(|w| w.message.contains("meet"))
        .collect()
}

fn assert_one_warning_at_u(m: &Model<OcctShape>) {
    let found = point_warnings(m);
    assert_eq!(found.len(), 1, "warnings: {:?}", m.warnings);
    let w = found[0];
    assert_eq!((w.line, w.col), (1, MINUS_COL), "position: {w}");
    assert!(w.message.contains("`u`"), "no statement name in: {w}");
    for needle in ["3 regions", "2 of them", "(0, 0)", "2.41"] {
        assert!(w.message.contains(needle), "missing {needle:?} in: {w}");
    }
    let hint = w.hint.to_lowercase();
    for needle in ["tangent", "start the outline", "overlap", "separate"] {
        assert!(hint.contains(needle), "missing {needle:?} in the hint: {w}");
    }
}

#[test]
fn the_reproducer_warns_at_the_minus_and_keeps_its_solid() {
    let m = ok(&format!("{U}result = extrude(u, 10)\n"));
    assert_one_warning_at_u(&m);
    let metrics = K.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 3);
    assert!(
        (metrics.volume - S_VOLUME).abs() <= 1e-6 * S_VOLUME,
        "volume {}, expected {S_VOLUME}",
        metrics.volume
    );
}

#[test]
fn the_profile_used_only_as_a_tool_warns_too() {
    let m = ok(&format!("{U}result = box(30, 30, 30) - extrude(u, 10)\n"));
    assert_one_warning_at_u(&m);
}

#[test]
fn the_fixed_outline_gives_no_warning() {
    let m = ok(
        "u = polygon([[-4, 5], [4, 5], [4, 20], [-4, 20]]) - circle(5, at=[0, 5])\n\
         result = extrude(u, 10)\n",
    );
    assert!(point_warnings(&m).is_empty(), "warnings: {:?}", m.warnings);
}

#[test]
fn a_union_of_apart_rectangles_gives_no_warning() {
    let m = ok("u = rect(4, 4, at=[0, 0]) + rect(4, 4, at=[10, 0])\nresult = extrude(u, 3)\n");
    assert!(point_warnings(&m).is_empty(), "warnings: {:?}", m.warnings);
}

/// Review check: a later `-` of the same expression removes the slivers (the rect 8 × 4
/// centred at (0, 2) covers y 0..4, the slivers lie in y 0..2), so the statement's value is
/// one region and no warning names the intermediate difference.
#[test]
fn slivers_removed_by_a_later_cut_give_no_warning() {
    let m = ok(
        "u = polygon([[-4, 0], [4, 0], [4, 20], [-4, 20]]) - circle(5, at=[0, 5]) \
         - rect(8, 4, at=[0, 2])\nresult = extrude(u, 10)\n",
    );
    assert!(point_warnings(&m).is_empty(), "warnings: {:?}", m.warnings);
}

/// Review check: a later `-` that leaves the slivers keeps one warning, not one per `-`.
#[test]
fn slivers_kept_by_a_later_cut_warn_once() {
    let m = ok(
        "u = polygon([[-4, 0], [4, 0], [4, 20], [-4, 20]]) - circle(5, at=[0, 5]) \
         - circle(1, at=[0, 15])\nresult = extrude(u, 10)\n",
    );
    assert_eq!(point_warnings(&m).len(), 1, "warnings: {:?}", m.warnings);
}

#[test]
fn a_difference_into_apart_regions_gives_no_warning() {
    let m = ok("u = rect(20, 4) - rect(2, 10)\nresult = extrude(u, 3)\n");
    assert!(point_warnings(&m).is_empty(), "warnings: {:?}", m.warnings);
}
