//! T109 acceptance checks: a missing `,` before a one-item list on the same line names the
//! comma, not an index.
//!
//! No expected value comes from cadai: the error checks assert only that the program does
//! not run silently and that the error names the missing `,`; the valid checks read their
//! values off the list literals.
//! Error columns: counted with `awk '{print index($0, "[")}'` on each source line.

use cad_kernel::OcctKernel;
use cad_lang::{eval, parse, LangError};

fn assert_names_missing_comma(e: &LangError) {
    let text = e.to_string();
    assert!(
        e.hint.contains("`,`") && e.hint.contains("list item"),
        "hint does not name a missing `,` before a list item: {text:?}"
    );
}

#[test]
fn one_item_list_after_a_space_is_not_an_index() {
    // `[0, 0] [1]` parsed as an index gives the number 0 silently.
    let src = "pts = [[0, 0] [1], [5, 5]]\nresult = polygon(pts).extrude(1)\n";
    let e = match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    };
    assert_names_missing_comma(&e);
    // "pts = [[0, 0] [1], [5, 5]]": the `[` of `[1]` is at col 15.
    assert_eq!((e.line, e.col), (1, 15), "wrong position: {e}");
}

#[test]
fn spaced_index_outside_brackets_is_an_error_like_the_gbnf() {
    // The GBNF line rule has no whitespace before an index, so the parser rejects it too.
    let src = "v = [3, 5]\nx = v [1]\n";
    let e = match parse(src) {
        Ok(_) => panic!("expected a parse error for {src:?}"),
        Err(e) => e,
    };
    // "x = v [1]": the `[` is at col 7.
    assert_eq!((e.line, e.col), (2, 7), "wrong position: {e}");
    assert!(
        e.hint.contains("space"),
        "hint does not name the space: {e}"
    );
}

#[test]
fn unspaced_index_still_works_in_and_out_of_lists() {
    // [3, 5][1] = 5 and pts[1][0] = 10, read off the literals.
    let src = "pts = [[0, 0], [10, 0], [0, 5]]\n\
               a = [3, 5][1]\n\
               q = [[pts[1][0], 0], [a, 0], [0, [3, 5][1]]]\n\
               result = box(1, 1, 1).move(q[0][0] - a - pts[1][0], 0, 0)\n";
    eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected success, got: {e}"));
}
