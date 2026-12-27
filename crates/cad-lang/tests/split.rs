//! T022 acceptance checks: a cut that splits the part into separate solids is an error, for
//! `-`, `difference`, `pocket`, `groove`, `hole`, `shell` and `&`. Rule (written in
//! `grammar/cad.ebnf` next to the union rule): one part is one connected solid; a cut whose
//! result has more solids than the part is rejected.
//!
//! Provenance of expected values: analytic.
//! - Error positions: counted from the source text; a method call is placed at its method
//!   name, a function call at its name, a binary operation at its operator, a hole error at
//!   its point argument (a named argument at its name; parser and T019 convention).
//! - `box(30, 10, 10)` spans x ∈ [0, 30]; the cutter `box(10, 10, 10).move(10, 0, 0)` spans
//!   x ∈ [10, 20] over the full y and z range, so x ∈ [0, 10] and [20, 30] remain apart.
//! - `rect(10, 10)` on a plane with origin [10, 0, 10] and normal +Z covers the same
//!   x ∈ [10, 20], y ∈ [0, 10]; a through pocket cuts the full height.
//! - `cylinder(5, 30)` has r ≤ 5, z ∈ [0, 30]; the square u ∈ [0, 6], v ∈ [10, 20] on XZ
//!   turned about Z removes all of z ∈ [10, 20].
//! - `box(30, 4, 10)`: a ⌀6 through hole at x = 15, y = 2 spans y ∈ [−1, 5] ⊃ [0, 4] over
//!   the full height, so x < 12 and x > 18 remain apart.
//! - `box(20, 20, 10)` shelled 2 with its four side faces open keeps only the top and bottom
//!   walls (z ∈ [0, 2] and [8, 10]), which share no material; OCCT fails on it (guard).
//! - U shape `box(30, 10, 10) − box(10, 10, 5).move(10, 0, 5)` intersected with
//!   `box(30, 10, 5).move(0, 0, 5)` keeps the two prongs x ∈ [0, 10] and [20, 30].
//! - Guard: `box(30, 10, 10) − box(10, 10, 5).move(10, 0, 5)` is one solid,
//!   V = 3000 − 500 = 2500.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const BAR: &str = "bar = box(30, 10, 10)\n";

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn assert_at(e: &LangError, line: usize, col: usize) {
    assert_eq!((e.line, e.col), (line, col), "wrong position: {e}");
}

fn assert_mentions(text: &str, words: &[&str]) {
    let text = text.to_lowercase();
    for w in words {
        assert!(text.contains(w), "{text:?} does not mention {w:?}");
    }
}

#[test]
fn minus_that_splits_the_part_is_an_error() {
    let e = err(&format!(
        "{BAR}cutter = box(10, 10, 10).move(10, 0, 0)\nparts = bar - cutter"
    ));
    assert_at(&e, 3, 13);
    assert_mentions(&e.message, &["`parts`", "-", "2 separate solids"]);
    assert_mentions(&e.hint, &["position"]);
}

#[test]
fn difference_that_splits_the_part_is_an_error() {
    let e = err(&format!(
        "{BAR}parts = difference(bar, box(10, 10, 10).move(10, 0, 0))"
    ));
    assert_at(&e, 2, 9);
    assert_mentions(&e.message, &["`parts`", "difference", "2 separate solids"]);
    assert_mentions(&e.hint, &["position"]);
}

#[test]
fn pocket_that_splits_the_part_is_an_error() {
    let e = err(&format!(
        "{BAR}parts = bar.pocket(rect(10, 10, plane=plane(origin=[10, 0, 10])), through=true)"
    ));
    assert_at(&e, 2, 13);
    assert_mentions(&e.message, &["`parts`", "pocket", "2 separate solids"]);
    assert_mentions(&e.hint, &["depth", "position"]);
}

#[test]
fn groove_that_splits_the_part_is_an_error() {
    let e = err("shaft = cylinder(5, 30)\n\
         parts = shaft.groove(polygon([[0, 10], [6, 10], [6, 20], [0, 20]], plane=XZ))");
    assert_at(&e, 2, 15);
    assert_mentions(&e.message, &["`parts`", "groove", "2 separate solids"]);
    assert_mentions(&e.hint, &["depth", "position"]);
}

#[test]
fn hole_that_splits_the_part_is_an_error() {
    let line = "parts = bar.hole(bar.face(\">Z\"), at=[15, 2, 10], diameter=6, through=true)";
    let e = err(&format!("bar = box(30, 4, 10)\n{line}"));
    // A named argument is placed at its name (`at=`).
    let col = line.find("at=[15, 2, 10]").unwrap() + 1;
    assert_at(&e, 2, col);
    assert_mentions(&e.message, &["`parts`", "hole", "2 separate solids"]);
    assert_mentions(&e.hint, &["diameter", "position"]);
}

/// Guard: OCCT's MakeThickSolid fails instead of returning separate walls (probed in T022
/// research: box with the 4 side faces open, cylinder with its side open), so this passes
/// before the T022 change. The solid-count rule in `shell` covers a kernel that would split.
#[test]
fn shell_that_would_split_the_part_is_an_error() {
    let e = err("b = box(20, 20, 10)\nparts = b.shell(b.faces(\"#Z\"), 2)");
    assert_at(&e, 2, 11);
    assert_mentions(&e.message, &["`parts`", "shell"]);
    assert_mentions(&e.hint, &["open faces"]);
}

#[test]
fn intersection_that_splits_the_part_is_an_error() {
    let e = err(&format!(
        "{BAR}u = bar - box(10, 10, 5).move(10, 0, 5)\n\
         parts = u & box(30, 10, 5).move(0, 0, 5)"
    ));
    assert_at(&e, 3, 11);
    assert_mentions(&e.message, &["`parts`", "&", "2 separate solids"]);
    assert_mentions(&e.hint, &["position"]);
}

/// Guard against a false positive: a cut that leaves one solid still passes.
#[test]
fn cut_that_leaves_one_solid_passes() {
    let m = eval(
        &OcctKernel,
        &format!("{BAR}result = bar - box(10, 10, 5).move(10, 0, 5)"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let m = OcctKernel.metrics(m.result()).unwrap();
    assert_eq!(m.solids, 1);
    assert!((m.volume - 2500.0).abs() < 1e-6, "volume {}", m.volume);
}

#[test]
fn grammar_states_the_cut_rule() {
    let g = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../grammar/cad.ebnf"
    ))
    .unwrap();
    assert_mentions(&g, &["splits the part"]);
}

// T284: a split `-` or `&` is a tool of separate solids until it is output or used as a
// part. Provenance (analytic): `body` = box(40, 40, 20, center) = 32000. `bar` =
// cylinder(5, 60) turned +90° about X (axis along −Y), moved +30 in y: y ∈ [−30, 30] on the
// axis z = 0. `box(60, 10, 60, center)` removes y ∈ [−5, 5], so two R5 pins remain; inside
// the body (y ∈ [−20, 20]) each is 15 long: V = 32000 − 2·π·25·15.
// `&` form: cylinder(5, 50) at y ∈ [−25, 25]; `keep` = the cube 60 less the tunnel
// y ∈ [−5, 5], z ∈ [−20, 20] along x, so `bar & keep` is the pins y ∈ [−25, −5] and
// [5, 25]; inside the body each is 15 long: the same V.

const PINS: &str = "body = box(40, 40, 20, center=true)\n\
                    bar = cylinder(5, 60).rotate(90, axis=X).move(0, 30, 0)\n";

fn one_solid(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected success for {src:?}: {e}"));
    let m = OcctKernel.metrics(m.result()).unwrap();
    assert!(m.valid, "invalid result for {src:?}");
    assert_eq!(m.solids, 1, "solids for {src:?}");
    m.volume
}

fn assert_pins_cut(v: f64) {
    let want = 32000.0 - 2.0 * std::f64::consts::PI * 25.0 * 15.0;
    assert!(
        (v - want).abs() <= 1e-6 * want,
        "volume {v} expected {want}"
    );
}

#[test]
fn split_difference_cut_away_as_a_tool() {
    assert_pins_cut(one_solid(&format!(
        "{PINS}pins = bar - box(60, 10, 60, center=true)\nresult = body - pins\n"
    )));
}

#[test]
fn split_difference_call_cut_away_as_a_tool() {
    assert_pins_cut(one_solid(&format!(
        "{PINS}pins = difference(bar, box(60, 10, 60, center=true))\nresult = body - pins\n"
    )));
}

#[test]
fn split_difference_inline_cut_away_as_a_tool() {
    assert_pins_cut(one_solid(&format!(
        "{PINS}result = body - (bar - box(60, 10, 60, center=true))\n"
    )));
}

#[test]
fn split_intersection_cut_away_as_a_tool() {
    assert_pins_cut(one_solid(
        "body = box(40, 40, 20, center=true)\n\
         bar = cylinder(5, 50).rotate(90, axis=X).move(0, 25, 0)\n\
         keep = box(60, 60, 60, center=true) - box(70, 10, 40, center=true)\n\
         pins = bar & keep\n\
         result = body - pins\n",
    ));
}

#[test]
fn split_difference_as_output_is_an_error_at_its_minus() {
    let e = err(&format!(
        "{PINS}pins = bar - box(60, 10, 60, center=true)\nresult = pins\n"
    ));
    assert_at(&e, 3, 12);
    assert_mentions(&e.message, &["`pins", "-", "2 separate solids"]);
    assert_mentions(&e.hint, &["position"]);
}

#[test]
fn split_part_used_as_a_part_is_an_error() {
    let e = err(&format!(
        "{PINS}parts = body - box(10, 60, 30, center=true)\n\
         m = parts.fillet(parts.edges(\"|Z\"), 1)\n"
    ));
    assert_at(&e, 4, 11);
    assert_mentions(
        &e.message,
        &["fillet", "`parts`", "line 3", "2 separate solids"],
    );
}

#[test]
fn grammar_and_errors_reference_state_the_split_tool() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    for file in [
        "grammar/cad.ebnf",
        "skills/cadai-modeling/references/errors.md",
    ] {
        let text = std::fs::read_to_string(format!("{root}/{file}")).unwrap();
        assert_mentions(&text, &["a - b or a & b that splits"]);
    }
}
