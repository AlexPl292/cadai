//! T071 acceptance checks: `group(shapes)`, a tool of several separate solids.
//!
//! Provenance of expected values: analytic.
//! - Plate 60 × 40 × 10 minus three disjoint through cylinders r 3: V = 24000 − 3·π·9·10.
//! - Two disjoint boxes 1³ and 2³: V = 1 + 8 = 9, 2 solids.
//! - Two boxes 10³, the second moved by 5 along X: union 15 × 10 × 10 = 1500, 1 solid.
//! - A through hole r 3 in the plate has two rim circles of radius 3 (top and bottom).
//! - Error positions: a function call is at its name, a list item at the item, a positional
//!   argument at its first token. Columns counted with `awk '{print index($0, "...")}'`.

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
    OcctKernel.metrics(ok(src).result()).unwrap()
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

fn assert_at(e: &LangError, line: usize, col: usize) {
    assert_eq!((e.line, e.col), (line, col), "wrong position for: {e}");
}

fn assert_mentions(text: &str, words: &[&str]) {
    let low = text.to_lowercase();
    for w in words {
        assert!(
            low.contains(&w.to_lowercase()),
            "{text:?} does not mention {w:?}"
        );
    }
}

const PLATE: &str = "plate = box(60, 40, 10)\n\
                     c1 = cylinder(3, 20).move(10, 10, -5)\n\
                     c2 = cylinder(3, 20).move(30, 30, -5)\n\
                     c3 = cylinder(3, 20).move(50, 15, -5)\n";

#[test]
fn plate_minus_a_group_of_three_holes() {
    for line in [
        "result = plate - group([c1, c2, c3])",
        "result = plate - compound([c1, c2, c3])",
        "result = plate - tools([c1, c2, c3])",
        "result = plate.difference(group(shapes=[c1, c2, c3]))",
    ] {
        let m = metrics(&format!("{PLATE}{line}\n"));
        assert_close(m.volume, 24000.0 - 3.0 * PI * 9.0 * 10.0);
        assert_eq!(m.solids, 1, "{line}");
        assert!(m.valid, "{line}");
    }
}

#[test]
fn group_of_separate_boxes_keeps_both_solids() {
    let m = metrics("a = box(1, 1, 1)\nb = box(2, 2, 2).move(10, 0, 0)\nresult = group([a, b])\n");
    assert_close(m.volume, 9.0);
    assert_eq!(m.solids, 2);
}

#[test]
fn overlapping_members_merge() {
    let m =
        metrics("a = box(10, 10, 10)\nb = box(10, 10, 10).move(5, 0, 0)\nresult = group([a, b])\n");
    assert_close(m.volume, 1500.0);
    assert_eq!(m.solids, 1);
}

#[test]
fn group_of_one_shape_is_that_shape() {
    let m = metrics("a = box(2, 3, 4)\nresult = group([a])\n");
    assert_close(m.volume, 24.0);
    assert_eq!(m.solids, 1);
}

#[test]
fn members_keep_their_tags() {
    let m = ok(&format!(
        "{PLATE}part = plate - group([c1, c2, c3])\nrims = part.edges(created_by=c2)\n"
    ));
    let rims = m.selection("rims").expect("selection `rims`");
    let circles: Vec<_> = rims
        .items
        .iter()
        .filter(|e| e.kind.name() == "circle")
        .collect();
    assert_eq!(circles.len(), 2, "rims: {:?}", rims.items);
    for c in circles {
        assert_close(c.radius.expect("circle radius"), 3.0);
        assert!(
            (c.center[0] - 30.0).abs() < 1e-6 && (c.center[1] - 30.0).abs() < 1e-6,
            "rim of c2 not at (30, 30): {:?}",
            c.center
        );
    }
}

#[test]
fn group_added_to_a_part_must_touch_it_with_every_member() {
    // Boss a on the plate top; boss b floats 50 above it.
    let e = err("plate = box(60, 40, 10)\n\
                 a = cylinder(3, 5).move(10, 10, 10)\n\
                 b = cylinder(3, 5).move(30, 30, 60)\n\
                 result = plate + group([a, b])\n");
    assert_at(&e, 4, 16);
    assert_mentions(&e.message, &["`result`", "separate solids"]);
}

#[test]
fn empty_group_is_an_error_at_the_call() {
    let e = err("result = group([])\n");
    assert_at(&e, 1, 10);
    assert_mentions(&e.message, &["group", "shape"]);
}

#[test]
fn item_that_is_not_a_shape_is_an_error_at_the_item() {
    let e = err("a = box(1, 1, 1)\nresult = group([a, 5])\n");
    assert_at(&e, 2, 20);
    assert_mentions(&e.message, &["group", "shape", "number"]);
}

#[test]
fn argument_that_is_not_a_list_is_an_error() {
    let e = err("a = box(1, 1, 1)\nresult = group(a)\n");
    assert_at(&e, 2, 16);
    assert_mentions(&e.message, &["group", "list"]);
    assert_mentions(&e.hint, &["group(["]);
}

#[test]
fn disjoint_plus_hint_names_group_and_cutting_one_by_one() {
    let e = err("a = cylinder(3, 20)\n\
                 b = cylinder(3, 20).move(30, 0, 0)\n\
                 holes = a + b\n");
    assert_mentions(&e.hint, &["group([", "- a - b"]);
}
