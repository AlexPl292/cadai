//! T073 acceptance checks: profile `-` and `&` may give several separate regions;
//! `extrude`, `pad` and `pocket` use every region; one-region operations name the count.
//!
//! Provenance of expected values: analytic (rectangle and circle areas times heights).
//! - `rect(90, 10)` at [5, 5] minus `rect(10, 20)` at [45, 0]: two 40 × 10 regions, area 800.
//! - `rect(30, 10)` minus `rect(10, 10)` at [10, 0]: two 10 × 10 regions, area 200.
//! - `rect(30, 20)` minus the notch `rect(10, 10)` at [10, 10] is a U; `& rect(30, 10)` at
//!   [0, 10] keeps the two 10 × 10 arms, area 200.
//! - `rect(50, 20)` minus `rect(10, 20)` at [20, 0]: two 20 × 20 regions; minus a circle r 3
//!   inside each: 800 − 2·π·3².

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn metrics(src: &str) -> Metrics {
    let m = OcctKernel.metrics(ok(src).result()).unwrap();
    assert!(m.valid, "invalid result for {src:?}");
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

fn assert_close(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "got {got}, expected {want}"
    );
}

fn assert_mentions_all(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "error {text:?} does not mention {w:?}"
        );
    }
}

/// Two 10 × 10 regions on XY: x 0..10 and x 20..30, y 0..10.
const TWO: &str = "p = rect(30, 10) - rect(10, 10, plane=plane([10, 0, 0], Z))\n";

#[test]
fn pocket_with_a_two_region_profile() {
    let m = metrics(
        "result = box(100, 20, 10).pocket((rect(90, 10, plane=plane([5, 5, 10], Z)) - \
         rect(10, 20, plane=plane([45, 0, 10], Z))), 4)\n",
    );
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 20000.0 - 4.0 * (90.0 * 10.0 - 10.0 * 10.0));
}

#[test]
fn extrude_of_two_regions_gives_two_solids() {
    let m = metrics(&format!("{TWO}result = extrude(p, 5)\n"));
    assert_eq!(m.solids, 2);
    assert_close(m.volume, 1000.0);
}

#[test]
fn symmetric_extrude_of_two_regions() {
    let m = metrics(&format!("{TWO}result = extrude(p, 6, symmetric=true)\n"));
    assert_eq!(m.solids, 2);
    assert_close(m.volume, 1200.0);
}

#[test]
fn box_plus_two_region_extrude_is_one_solid_when_both_touch() {
    // Box 30 × 10 × 2 (600) plus the parts of both prisms above z = 2: 2 · 100 · 3.
    let m = metrics(&format!("{TWO}result = box(30, 10, 2) + extrude(p, 5)\n"));
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 600.0 + 600.0);
}

#[test]
fn box_plus_two_region_extrude_where_one_misses_is_an_error() {
    let e = err(&format!("{TWO}result = box(5, 10, 2) + extrude(p, 5)\n"));
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["separate solids"]);
}

#[test]
fn pad_with_a_two_region_profile() {
    let m = metrics(
        "q = rect(30, 10, plane=XY.offset(2)) - rect(10, 10, plane=plane([10, 0, 2], Z))\n\
         result = pad(box(30, 10, 2), q, 3)\n",
    );
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 600.0 + 2.0 * 100.0 * 3.0);
}

#[test]
fn intersection_may_give_two_regions() {
    let m = metrics(
        "u = rect(30, 20) - rect(10, 10, plane=plane([10, 10, 0], Z))\n\
         result = extrude(u & rect(30, 10, plane=plane([0, 10, 0], Z)), 1)\n",
    );
    assert_eq!(m.solids, 2);
    assert_close(m.volume, 200.0);
}

#[test]
fn each_region_may_have_a_hole() {
    let m = metrics(
        "p = rect(50, 20) - rect(10, 20, plane=plane([20, 0, 0], Z))\n\
         p = p - circle(3, at=[10, 10]) - circle(3, at=[40, 10])\n\
         result = extrude(p, 1)\n",
    );
    assert_eq!(m.solids, 2);
    assert_close(m.volume, 800.0 - 2.0 * PI * 9.0);
}

#[test]
fn a_bridge_joins_two_regions_into_one() {
    // 200 + the 10 × 4 bridge between x 10 and 20.
    let m = metrics(&format!(
        "{TWO}result = extrude(p + rect(10, 4, plane=plane([10, 3, 0], Z)), 1)\n"
    ));
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 240.0);
}

#[test]
fn moved_two_region_profile_pockets_the_top() {
    let m = metrics(
        "p = rect(90, 10, plane=plane([5, 5, 0], Z)) - rect(10, 20, plane=plane([45, 0, 0], Z))\n\
         result = box(100, 20, 10).pocket(p.move(0, 0, 10), 4)\n",
    );
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 20000.0 - 4.0 * 800.0);
}

#[test]
fn union_of_profiles_that_do_not_touch_stays_an_error() {
    let e = err("result = rect(10, 10) + rect(10, 10, plane=plane([20, 0, 0], Z))\n");
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions_all(&e, &["do not touch"]);
}

#[test]
fn union_that_leaves_an_input_split_does_not_claim_no_touch() {
    // The rect shares the edge x = 0 with the left region; the right region stays apart.
    let e = err(&format!(
        "{TWO}q = p + rect(5, 5, plane=plane([-5, 0, 0], Z))\n"
    ));
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["2 separate regions"]);
    assert!(
        !e.to_string().to_lowercase().contains("do not touch"),
        "the profiles touch, but the error says they do not: {e}"
    );
}

/// `src` (line 2 after `TWO`) fails at column `col` with a message that names the
/// operation, the region count and the way out.
fn one_region_error(src: &str, col: usize, op: &str) {
    let e = err(&format!("{TWO}{src}"));
    assert_eq!((e.line, e.col), (2, col), "{e}");
    assert_mentions_all(&e, &[op, "2 separate regions", "one region"]);
    assert!(
        e.hint.to_lowercase().contains("split"),
        "hint does not say to split the profile: {e}"
    );
}

#[test]
fn fillet2d_of_two_regions_is_an_error() {
    // awk '{print index($0, "fillet2d")}' on "result = fillet2d(p, 2)" → 10
    one_region_error("result = fillet2d(p, 2)\n", 10, "fillet2d");
}

#[test]
fn offset2d_of_two_regions_is_an_error() {
    // awk '{print index($0, "offset2d")}' on "result = extrude(offset2d(p, 1), 1)" → 18
    one_region_error("result = extrude(offset2d(p, 1), 1)\n", 18, "offset2d");
}

#[test]
fn revolve_of_two_regions_is_an_error() {
    // awk '{print index($0, "revolve")}' on "result = revolve(p.move(5, 0, 0), axis=Y)" → 10
    one_region_error("result = revolve(p.move(5, 0, 0), axis=Y)\n", 10, "revolve");
}

#[test]
fn sweep_of_two_regions_is_an_error() {
    // awk '{print index($0, "sweep")}' on the line → 10
    one_region_error(
        "result = sweep(p, path3d([[0, 0, 0], [0, 0, 20]]))\n",
        10,
        "sweep",
    );
}

#[test]
fn loft_section_of_two_regions_is_an_error_at_the_item() {
    // awk '{print index($0, "p,")}' on the line → 16 (the item `p`)
    one_region_error(
        "result = loft([p, rect(30, 10, plane=XY.offset(10))])\n",
        16,
        "loft",
    );
}

#[test]
fn hull_item_of_two_regions_is_an_error_at_the_item() {
    // awk '{print index($0, "p,")}' on the line → 24 (the item `p`)
    one_region_error(
        "result = extrude(hull([p, circle(3, at=[50, 0])]), 1)\n",
        24,
        "hull",
    );
}
