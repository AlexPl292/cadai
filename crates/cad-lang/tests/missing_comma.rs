//! T108 acceptance checks: a missing `,` between list items names the comma, not the index.
//!
//! The programs below are lists whose items are written without a `,` between them. No
//! expected value comes from cadai: the checks assert only that the program does not run
//! silently and that the error names the missing `,`.
//! Error columns: counted with `awk '{print index($0, "[")}'` on each source line.

use cad_kernel::OcctKernel;
use cad_lang::{eval, parse, LangError};

fn parse_err(src: &str) -> LangError {
    match parse(src) {
        Ok(_) => panic!("expected a parse error for {src:?}"),
        Err(e) => e,
    }
}

fn assert_names_missing_comma(e: &LangError) {
    let text = e.to_string();
    assert!(
        e.hint.contains("`,`") && e.hint.contains("list item"),
        "hint does not name a missing `,` before a list item: {text:?}"
    );
}

#[test]
fn missing_comma_before_a_point_on_a_new_line_names_the_comma() {
    let src = "p = polyline([\n  [0, 0]\n  [10, 0],\n  [0, 5],\n])\n";
    let e = parse_err(src);
    assert_names_missing_comma(&e);
    // Line 3 "  [10, 0],": the `[` is at col 3.
    assert_eq!((e.line, e.col), (3, 3), "wrong position: {e}");
}

#[test]
fn one_item_list_on_a_new_line_is_not_an_index() {
    // `[0, 0]\n  [1]` parsed as an index gives a number silently.
    let src = "pts = [\n  [0, 0]\n  [1],\n  [5, 5],\n]\n\
               result = polygon(pts).extrude(1)\n";
    let e = match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    };
    assert_names_missing_comma(&e);
    // Line 3 "  [1],": the `[` is at col 3.
    assert_eq!((e.line, e.col), (3, 3), "wrong position: {e}");
}

#[test]
fn missing_comma_on_one_line_names_the_comma() {
    let src = "pts = [[0, 0] [10, 0], [0, 5]]\n";
    let e = parse_err(src);
    assert_names_missing_comma(&e);
}

#[test]
fn index_on_the_same_line_inside_a_list_still_works() {
    let src = "pts = [[0, 0], [10, 0], [0, 5]]\n\
               q = [\n  pts[1],\n  pts[2],\n  [pts[0][0], 0],\n]\n\
               result = box(1, 1, 1).move(q[0][0], 0, 0)\n";
    eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected success, got: {e}"));
}
