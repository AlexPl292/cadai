//! T104 acceptance checks: index a list or vector with `v[i]`.
//!
//! Provenance of expected values: the indexed item is read off the literal in the source
//! (`[3, 4][0]` = 3, Python rule for negative indices: `v[-1]` is the last item). A number is
//! read back as the x offset of a moved unit box: `box(1, 1, 1).move(v, 0, 0)` has bbox
//! min x = v (box corner at the origin, `grammar/cad.ebnf`). Triangle (0,0) (10,0) (0,5):
//! area 10·5/2 = 25, so the extrusion by 1 has volume 25.
//! Error columns: counted with `awk '{print index($0, "[2]")}'` style on each source line.

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, parse, ExprKind, LangError};

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

/// The number expression `expr`, evaluated after the statements in `setup`.
fn num(setup: &str, expr: &str) -> f64 {
    metrics(&format!(
        "{setup}result = box(1, 1, 1).move({expr}, 0, 0)\n"
    ))
    .bbox
    .min[0]
}

fn assert_num(setup: &str, expr: &str, want: f64) {
    let got = num(setup, expr);
    assert!(
        (got - want).abs() <= 1e-9 * want.abs().max(1.0),
        "{expr} = {got}, expected {want}"
    );
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(
                !e.hint.trim().is_empty(),
                "error without a hint for {src:?}: {e}"
            );
            e
        }
    }
}

fn assert_at(e: &LangError, line: usize, col: usize) {
    assert_eq!((e.line, e.col), (line, col), "wrong position: {e}");
}

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = e.to_string();
    for w in words {
        assert!(text.contains(w), "error {text:?} does not mention {w:?}");
    }
}

// ---- values -----------------------------------------------------------------------------

#[test]
fn index_a_vector_item_into_arithmetic() {
    // v = [3, 4]: v[0] * 2 = 3 * 2 = 6.
    assert_num("v = [3, 4]\nx = v[0] * 2\n", "x", 6.0);
}

#[test]
fn negative_index_counts_from_the_end() {
    assert_num("v = [3, 4]\n", "v[-1]", 4.0); // last item
    assert_num("v = [3, 4]\n", "v[-2]", 3.0); // first item
}

#[test]
fn index_a_list_literal_and_a_computed_vector() {
    assert_num("", "[1, 2, 3][1]", 2.0);
    // pu = [-a, 0] + d * s with a = 2, d = 3, s = [1, 2]: [-2 + 3, 0 + 6] = [1, 6].
    assert_num(
        "a = 2\nd = 3\ns = [1, 2]\npu = [-a, 0] + d * s\n",
        "pu[1]",
        6.0,
    );
    assert_num(
        "a = 2\nd = 3\ns = [1, 2]\npu = [-a, 0] + d * s\n",
        "pu[0]",
        1.0,
    );
}

#[test]
fn computed_whole_index_works() {
    // 4 / 2 - 1 = 1 → second item.
    assert_num("v = [3, 4, 5]\n", "v[4 / 2 - 1]", 4.0);
}

#[test]
fn nested_list_index_and_polygon_unchanged() {
    let p = "p = [[0, 0], [10, 0], [0, 5]]\n";
    assert_num(p, "p[1][0]", 10.0);
    assert_num(p, "p[2][1]", 5.0);
    assert_num(p, "p[-1][-1]", 5.0);
    // Triangle area 10·5/2 = 25, extruded by 1.
    let m = metrics(&format!("{p}result = polygon(p).extrude(1)\n"));
    assert!((m.volume - 25.0).abs() < 1e-9, "volume {}", m.volume);
}

#[test]
fn list_item_keeps_its_type_as_a_point() {
    // polygon from indexed points: same triangle, area 25.
    let m =
        metrics("p = [[0, 0], [10, 0], [0, 5]]\nresult = polygon([p[0], p[1], p[2]]).extrude(1)\n");
    assert!((m.volume - 25.0).abs() < 1e-9, "volume {}", m.volume);
}

// ---- parse ------------------------------------------------------------------------------

fn value(src: &str) -> ExprKind {
    parse(src).unwrap().statements.remove(0).value.kind
}

#[test]
fn index_parses_after_calls_methods_and_indices() {
    match value("x = f(x)[0]\n") {
        ExprKind::Index { recv, .. } => {
            assert!(matches!(recv.kind, ExprKind::Call { .. }), "{recv:?}")
        }
        k => panic!("expected an index, got {k:?}"),
    }
    match value("x = pts[2][1]\n") {
        ExprKind::Index { recv, .. } => {
            assert!(matches!(recv.kind, ExprKind::Index { .. }), "{recv:?}")
        }
        k => panic!("expected an index, got {k:?}"),
    }
    match value("x = a.f(1)[0].g(2)\n") {
        ExprKind::Method { recv, name, .. } => {
            assert_eq!(name, "g");
            assert!(matches!(recv.kind, ExprKind::Index { .. }), "{recv:?}")
        }
        k => panic!("expected a method, got {k:?}"),
    }
    match value("x = [\n  1,\n  2,\n][\n  1\n]\n") {
        ExprKind::Index { recv, index } => {
            assert!(matches!(recv.kind, ExprKind::Vector(_)), "{recv:?}");
            assert!(
                matches!(index.kind, ExprKind::Num(n) if n == 1.0),
                "{index:?}"
            );
        }
        k => panic!("expected an index, got {k:?}"),
    }
}

#[test]
fn index_position_is_its_bracket() {
    let s = parse("x = pts[2][1]\n").unwrap();
    // "x = pts[2][1]": the second `[` is at col 11.
    assert_eq!(
        (
            s.statements[0].value.pos.line,
            s.statements[0].value.pos.col
        ),
        (1, 11)
    );
}

// ---- errors -----------------------------------------------------------------------------

#[test]
fn out_of_range_names_the_length() {
    // "x = v[2]": `[` at col 6.
    let e = err("v = [3, 4]\nx = v[2]\nresult = box(1, 1, 1)\n");
    assert_at(&e, 2, 6);
    assert_mentions(&e, &["index 2 out of range for a list of 2 items"]);
    let e = err("v = [3, 4]\nx = v[-3]\nresult = box(1, 1, 1)\n");
    assert_at(&e, 2, 6);
    assert_mentions(&e, &["index -3 out of range for a list of 2 items"]);
}

#[test]
fn nested_out_of_range_is_at_the_second_bracket() {
    // "x = p[1][2]": second `[` at col 9; p[1] = [10, 0] has 2 items.
    let e = err("p = [[0, 0], [10, 0]]\nx = p[1][2]\nresult = box(1, 1, 1)\n");
    assert_at(&e, 2, 9);
    assert_mentions(&e, &["index 2 out of range for a list of 2 items"]);
}

#[test]
fn non_whole_index_is_an_error() {
    let e = err("v = [3, 4]\nx = v[0.5]\nresult = box(1, 1, 1)\n");
    assert_at(&e, 2, 6);
    assert_mentions(&e, &["0.5", "whole number"]);
}

#[test]
fn non_number_index_is_an_error() {
    let e = err("v = [3, 4]\nx = v[\"a\"]\nresult = box(1, 1, 1)\n");
    assert_at(&e, 2, 6);
    assert_mentions(&e, &["a string", "whole number"]);
}

#[test]
fn indexing_a_shape_names_the_type_and_the_way_out() {
    let e = err("b = box(1, 1, 1)\nx = b[0]\n");
    assert_at(&e, 2, 6);
    assert_mentions(&e, &["cannot index a shape", ".faces("]);
}

#[test]
fn indexing_a_profile_names_the_type_and_the_way_out() {
    let e = err("p = rect(2, 3)\nx = p[0]\nresult = box(1, 1, 1)\n");
    assert_at(&e, 2, 6);
    assert_mentions(&e, &["cannot index a profile", "list"]);
}

#[test]
fn indexing_a_number_is_an_error() {
    let e = err("n = 3\nx = n[0]\nresult = box(1, 1, 1)\n");
    assert_at(&e, 2, 6);
    assert_mentions(&e, &["cannot index a number"]);
}
