//! T271 acceptance checks: a union (`+`, `union`) of disjoint solids is a tool value of
//! separate solids until it is joined to one part or cut; it is an error only where one part
//! is needed (the output, a part operation, a join where a member does not touch).
//!
//! Provenance of expected values: analytic.
//! - `box(40, 20, 2)` = 1600; `cylinder(2, 5)` = π·2²·5 = 20π. Two posts on the top face
//!   (z = 2), axes at (10, 10) and (30, 10), inside the box: V = 1600 + 40π.
//! - Three posts at x = 10, 20, 30 (gaps of 6 between r 2 posts): V = 1600 + 60π.
//! - `box(40, 20, 10)` = 8000; `cylinder(2, 10)` = π·2²·10 = 40π; two through holes at
//!   (10, 10) and (30, 10): V = 8000 − 80π. (The issue text says 8000 − 40π; one cylinder is
//!   40π, so two are 80π.)
//! - Error positions: a binary operation at its operator, a method call at its method name.
//!   Columns counted with `awk '{print index($0, "...")}'`.

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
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

fn assert_one_solid(m: &Metrics, want: f64) {
    assert!(m.valid, "invalid result");
    assert_eq!(m.solids, 1, "solids");
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume {} expected {want}",
        m.volume
    );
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

const POSTS: &str = "base = box(40, 20, 2)\n\
                     post = cylinder(2, 5).move(10, 10, 2)\n";

#[test]
fn disjoint_plus_joined_to_the_part_is_one_solid() {
    let m = metrics(&format!(
        "{POSTS}posts = post + post.move(20, 0, 0)\nresult = base + posts\n"
    ));
    assert_one_solid(&m, 1600.0 + 40.0 * PI);
}

#[test]
fn disjoint_union_call_joined_to_the_part_is_one_solid() {
    let m = metrics(&format!(
        "{POSTS}posts = union(post, post.move(20, 0, 0))\nresult = base + posts\n"
    ));
    assert_one_solid(&m, 1600.0 + 40.0 * PI);
}

#[test]
fn chain_of_three_disjoint_members_joined_to_the_part() {
    let m = metrics(&format!(
        "{POSTS}posts = post + post.move(10, 0, 0) + post.move(20, 0, 0)\n\
         result = base + posts\n"
    ));
    assert_one_solid(&m, 1600.0 + 60.0 * PI);
}

#[test]
fn moved_disjoint_union_joined_to_the_part() {
    let m = metrics(
        "base = box(40, 20, 2)\n\
         post = cylinder(2, 5).move(10, 10, 0)\n\
         posts = post + post.move(20, 0, 0)\n\
         result = base + posts.move(0, 0, 2)\n",
    );
    assert_one_solid(&m, 1600.0 + 40.0 * PI);
}

#[test]
fn disjoint_union_as_a_cutting_tool() {
    let m = metrics(
        "c = cylinder(2, 10).move(10, 10, 0)\n\
         result = box(40, 20, 10) - (c + c.move(20, 0, 0))\n",
    );
    assert_one_solid(&m, 8000.0 - 80.0 * PI);
}

/// Review finding: a loose union as the right operand of an intersection. The big box holds
/// both posts, so the intersection is the posts again: V = 1600 + 40π after the join.
#[test]
fn intersection_with_a_disjoint_union_on_the_right_joined_to_the_part() {
    for clip in [
        "box(100, 100, 100).move(-30, -30, -10) & posts",
        "intersection(box(100, 100, 100).move(-30, -30, -10), posts)",
    ] {
        let m = metrics(&format!(
            "{POSTS}posts = post + post.move(20, 0, 0)\nclip = {clip}\nresult = base + clip\n"
        ));
        assert_one_solid(&m, 1600.0 + 40.0 * PI);
    }
}

#[test]
fn disjoint_union_as_output_is_an_error_at_its_plus() {
    let e = err(&format!("{POSTS}posts = post + post.move(20, 0, 0)\n"));
    assert_eq!((e.line, e.col), (3, 14), "wrong position: {e}");
    assert_mentions(&e.message, &["`posts`", "separate solids"]);
}

#[test]
fn moved_disjoint_union_as_output_is_an_error() {
    let e = err(&format!(
        "{POSTS}posts = post + post.move(20, 0, 0)\nresult = posts.move(0, 0, 1)\n"
    ));
    assert_mentions(&e.message, &["`posts`", "separate solids"]);
}

#[test]
fn disjoint_union_added_where_a_member_does_not_touch_is_an_error() {
    let e = err("plate = box(60, 40, 10)\n\
                 s = cylinder(3, 5).move(10, 10, 10) + cylinder(3, 5).move(30, 30, 60)\n\
                 result = plate + s\n");
    assert!(e.line == 2 || e.line == 3, "wrong line: {e}");
    assert_mentions(&e.message, &["separate solids"]);
}

/// Two boxes of different heights, so that `">Z"` picks the top of the taller one only.
const LOOSE: &str = "p = box(10, 10, 10)\n\
                     q = box(10, 10, 4).move(30, 0, 0)\n\
                     s = p + q\n";

fn part_op_error(line: &str, method: &str) {
    let e = err(&format!("{LOOSE}{line}\n"));
    let col = line.find(method).expect("method in line") + 1;
    assert_eq!((e.line, e.col), (4, col), "wrong position: {e}");
    assert_mentions(&e.message, &["`s`", "separate solids", method]);
}

#[test]
fn fillet_on_a_disjoint_union_is_an_error() {
    part_op_error("r = s.edges(\">Z\").fillet(1)", "fillet");
}

#[test]
fn shell_on_a_disjoint_union_is_an_error() {
    part_op_error("r = s.faces(\">Z\").shell(1)", "shell");
}

#[test]
fn hole_on_a_disjoint_union_is_an_error() {
    part_op_error(
        "r = s.face(\">Z\").hole(at=[5, 5, 10], diameter=2, depth=3)",
        "hole",
    );
}

#[test]
fn draft_on_a_disjoint_union_is_an_error() {
    part_op_error("r = s.faces(\"#Z\").draft(5, XY)", "draft");
}

/// T284: a split cut is a loose tool like a disjoint union. `t` = two 10×10×10 halves of
/// `box(30, 10, 10)` less x ∈ [10, 20] (analytic); a part operation on it errors at its
/// call and names the split statement's line.
const SPLIT: &str = "bar = box(30, 10, 10)\n\
                     gap = box(10, 10, 10).move(10, 0, 0)\n\
                     s = bar - gap\n";

#[test]
fn fillet_on_a_split_cut_is_an_error() {
    let line = "r = s.edges(\">Z\").fillet(1)";
    let e = err(&format!("{SPLIT}{line}\n"));
    let col = line.find("fillet").unwrap() + 1;
    assert_eq!((e.line, e.col), (4, col), "wrong position: {e}");
    assert_mentions(&e.message, &["`s`", "separate solids", "fillet", "line 3"]);
}

#[test]
fn split_cut_joined_back_to_one_part() {
    // V = 3000 − 1000 + bridge box(30, 10, 2) on top (z 10..12) = 2000 + 600 = 2600.
    let m = metrics(&format!(
        "{SPLIT}result = s + box(30, 10, 2).move(0, 0, 10)\n"
    ));
    assert_one_solid(&m, 2600.0);
}
