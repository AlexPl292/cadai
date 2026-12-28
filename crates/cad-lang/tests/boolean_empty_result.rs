//! T297 acceptance checks: a boolean that gives no solid says what the operands are. It
//! says the operands are empty, the tool removes all of the first shape, or the shapes do
//! not overlap only when that is true; otherwise it calls the empty result a kernel fault,
//! names the retries that ran, and gives the kernel-fault remedies.
//!
//! The natural case (ModelMania 2013 P2, bench run 2026-12-28-2354: a union of two valid
//! solids that OCCT returns as empty, retries too) did not reduce below the full part, so
//! the kernel-fault checks use the fault hook `Fault::BooleansEmpty`: every boolean, plain
//! and retry, returns OCCT's empty result. The intersection with overlapping boxes and the
//! cut by a containing tool are real cases (cadai's OCCT returns no solid for both).
//!
//! Provenance of expected values: analytic.
//! - Box 10³ = 1000; box 2·3·4 = 24.
//! - Sphere r 5 at the origin and the box 10³ at (3, 3, 3): the boxes overlap in
//!   3..5 on each axis, but the box's nearest point (3, 3, 3) is 3√3 = 5.196 > 5 from the
//!   centre, so the solids share no volume.
//! - The cylinder r 2, h 20 at (5, 5, -5) has the box x 3..7, y 3..7, z -5..15: it does
//!   not contain the box 0..10. The box 20³ at (-5, -5, -5) contains it.
//! - Positions: a binary operation at its operator; columns counted with
//!   `awk '{print index($0, "+")}'`.

use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::OcctKernel;
use cad_lang::{eval, LangError};

const UNION: &str = "a = box(10, 10, 10)\nb = box(2, 3, 4).move(9, 0, 0)\nresult = a + b";
const CUT_THROUGH: &str = "result = box(10, 10, 10) - cylinder(2, 20).move(5, 5, -5)";
const CUT_ALL: &str = "result = box(10, 10, 10) - box(20, 20, 20).move(-5, -5, -5)";
const SPHERE_BOX: &str = "result = sphere(5) & box(10, 10, 10).move(3, 3, 3)";
const OVERLAP: &str = "result = box(10, 10, 10) & box(10, 10, 10).move(5, 5, 5)";
const APART: &str = "result = box(10, 10, 10) & box(5, 5, 5).move(20, 0, 0)";

fn empty_kernel() -> Faulty<OcctKernel> {
    Faulty {
        inner: OcctKernel,
        fault: Fault::BooleansEmpty,
    }
}

fn fails_with_empty(src: &str) -> LangError {
    match eval(&empty_kernel(), src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

fn fails_real(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

fn mentions(e: &LangError, words: &[&str]) {
    let text = format!("{} {}", e.message, e.hint).to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "{text:?} does not mention {w:?}"
        );
    }
}

fn not_mentions(e: &LangError, words: &[&str]) {
    let text = format!("{} {}", e.message, e.hint).to_lowercase();
    for w in words {
        assert!(!text.contains(&w.to_lowercase()), "{text:?} mentions {w:?}");
    }
}

/// The kernel-fault remedies of `BOOLEAN_FAULT_HINT`.
const FAULT_REMEDIES: [&str; 3] = [
    "kernel fault",
    "move or resize one operand",
    "another order",
];

/// The retries of the ladder.
const RETRIES: [&str; 3] = ["fuzzy", "glue mode", "split seams"];

#[test]
fn union_of_two_solids_with_no_result_is_a_kernel_fault() {
    let e = fails_with_empty(UNION);
    assert_eq!((e.line, e.col), (3, 12), "{e}");
    mentions(&e, &["no solid", "both operands are solids", "1000", "24"]);
    mentions(&e, &FAULT_REMEDIES);
    mentions(&e, &RETRIES);
    not_mentions(&e, &["operands are empty", "both operands are empty"]);
}

#[test]
fn union_error_names_the_operands() {
    let e = fails_with_empty(UNION);
    mentions(&e, &["`a`", "`b`"]);
}

#[test]
fn cut_by_a_tool_that_does_not_contain_the_part_is_a_kernel_fault() {
    let e = fails_with_empty(CUT_THROUGH);
    assert_eq!((e.line, e.col), (1, 26), "{e}");
    mentions(&e, &["no solid"]);
    mentions(&e, &FAULT_REMEDIES);
    mentions(&e, &RETRIES);
    not_mentions(&e, &["removes all of the first shape"]);
}

#[test]
fn cut_by_a_containing_tool_keeps_its_text() {
    for e in [fails_real(CUT_ALL), fails_with_empty(CUT_ALL)] {
        assert_eq!((e.line, e.col), (1, 26), "{e}");
        mentions(&e, &["the tool removes all of the first shape"]);
        not_mentions(&e, &["kernel fault"]);
    }
}

#[test]
fn intersection_of_overlapping_boxes_may_be_a_touch_or_a_kernel_fault() {
    for e in [fails_real(SPHERE_BOX), fails_with_empty(SPHERE_BOX)] {
        assert_eq!((e.line, e.col), (1, 20), "{e}");
        mentions(&e, &["no solid", "touch", "kernel fault"]);
        // Both remedies: make them overlap clearly, or the kernel-fault remedies.
        mentions(
            &e,
            &["overlap", "move or resize one operand", "another order"],
        );
        not_mentions(&e, &["the shapes do not overlap"]);
    }
    let e = fails_with_empty(OVERLAP);
    assert_eq!((e.line, e.col), (1, 26), "{e}");
    mentions(&e, &["touch", "kernel fault"]);
    mentions(&e, &RETRIES);
    not_mentions(&e, &["the shapes do not overlap"]);
}

#[test]
fn intersection_of_disjoint_boxes_keeps_its_text() {
    for e in [fails_real(APART), fails_with_empty(APART)] {
        assert_eq!((e.line, e.col), (1, 26), "{e}");
        mentions(&e, &["the shapes do not overlap"]);
        not_mentions(&e, &["kernel fault"]);
    }
}

#[test]
fn every_empty_result_keeps_the_trace_key_text() {
    // `evals/src/trace.rs` files these errors under `empty-result` by this text.
    for e in [
        fails_with_empty(UNION),
        fails_with_empty(CUT_THROUGH),
        fails_with_empty(CUT_ALL),
        fails_with_empty(OVERLAP),
        fails_with_empty(APART),
    ] {
        assert!(e.message.contains("the result is empty (no solid)"), "{e}");
    }
}
