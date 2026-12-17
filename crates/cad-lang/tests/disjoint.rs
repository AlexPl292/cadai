//! T021 acceptance checks: new material that does not touch the part is an error, for
//! `pad`, `revolution`, `union` and `+`. Rule (written in `grammar/cad.ebnf`): one part is
//! one connected solid; a union whose result has more solids than either operand is
//! rejected.
//!
//! Provenance of expected values: analytic.
//! - Error positions: counted from the source text; a method call is placed at its method
//!   name, a binary operation at its operator (parser convention).
//! - `box(10, 10, 10)` + `box(10, 10, 10).move(10, 0, 0)` share the face x = 10: one solid,
//!   V = 2 · 10³ = 2000.
//! - `box(50, 50, 8)` spans x, y ∈ [0, 50]; a circle r 4 at [100, 0] is 50 away from it.
//! - `cylinder(5, 20)` has r ≤ 5; the square u ∈ [20, 22] on XZ turned about Z has r ≥ 20.
//! - `box(10, 10, 10)` and `box(10, 10, 10).move(10, 10, 0)` share only the edge
//!   x = y = 10: no common face, so no single solid.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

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
fn pad_beside_the_part_is_an_error() {
    let e = err("plate = box(50, 50, 8)\n\
                 boss = plate.pad(circle(4, at=[100, 0], plane=XY.offset(8)), 3)");
    assert_at(&e, 2, 14);
    assert_mentions(&e.message, &["`boss`", "pad", "touch"]);
    assert_mentions(&e.hint, &["at=", "plane"]);
}

#[test]
fn pad_above_the_part_is_an_error() {
    let e = err("plate = box(50, 50, 8)\n\
                 boss = plate.pad(circle(4, at=[20, 20], plane=XY.offset(20)), 3)");
    assert_at(&e, 2, 14);
    assert_mentions(&e.message, &["`boss`", "pad", "touch"]);
    assert_mentions(&e.hint, &["plane"]);
}

#[test]
fn revolution_that_misses_the_part_is_an_error() {
    let e = err("shaft = cylinder(5, 20)\n\
                 ring = shaft.revolution(polygon([[20, 5], [22, 5], [22, 7], [20, 7]], plane=XZ))");
    assert_at(&e, 2, 14);
    assert_mentions(&e.message, &["`ring`", "revolution", "touch"]);
    assert_mentions(&e.hint, &["axis"]);
}

#[test]
fn plus_of_disjoint_shapes_is_an_error() {
    let e = err("a = box(10, 10, 10)\n\
                 b = box(10, 10, 10).move(30, 0, 0)\n\
                 result = a + b");
    assert_at(&e, 3, 12);
    assert_mentions(&e.message, &["`result`", "+", "touch"]);
}

#[test]
fn union_of_disjoint_shapes_is_an_error() {
    let e = err("a = box(10, 10, 10)\n\
                 b = box(10, 10, 10).move(30, 0, 0)\n\
                 result = union(a, b)");
    assert_at(&e, 3, 10);
    assert_mentions(&e.message, &["`result`", "union", "touch"]);
}

#[test]
fn union_touching_only_along_an_edge_is_an_error() {
    let e = err("a = box(10, 10, 10)\n\
                 b = box(10, 10, 10).move(10, 10, 0)\n\
                 result = a + b");
    assert_at(&e, 3, 12);
    assert_mentions(&e.message, &["`result`", "touch"]);
}

/// Guard against a false positive: operands that share a face still fuse into one solid.
#[test]
fn union_of_face_touching_shapes_is_one_solid() {
    let m = eval(
        &OcctKernel,
        "a = box(10, 10, 10)\nb = box(10, 10, 10).move(10, 0, 0)\nresult = a + b",
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let m = OcctKernel.metrics(m.result()).unwrap();
    assert_eq!(m.solids, 1);
    assert!((m.volume - 2000.0).abs() < 1e-6, "volume {}", m.volume);
}

#[test]
fn grammar_states_the_union_rule() {
    let g = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../grammar/cad.ebnf"
    ))
    .unwrap();
    assert_mentions(&g, &["one connected solid", "do not touch"]);
}
