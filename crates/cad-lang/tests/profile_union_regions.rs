//! T219 acceptance checks: profile `+` of profiles that do not touch gives one profile of
//! several regions, and `group([...])` takes profiles.
//!
//! Provenance of expected values: analytic (rectangle and circle areas times heights).
//! - Plate 40 × 40 centred, minus n circles r 3 inside it: 40² − n·π·3².
//! - Circles r 3 at x 0 and 12 and the centred bar 12 × 2 between their centres: each circle
//!   covers the part of the bar with |y| <= 1 up to x = √(9 − y²) from its centre, so the
//!   overlap is ∫₋₁¹ √(9 − y²) dy = √8 + 9·asin(1/3), and the area is
//!   2·9π + 24 − 2·(√8 + 9·asin(1/3)).
//! - Error positions: columns counted with `awk '{print index($0, "...")}'`.

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError, Session};

fn metrics(src: &str) -> Metrics {
    let model = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    let m = OcctKernel.metrics(model.result()).unwrap();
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

/// `expr` extruded by 1 has `regions` solids and the volume `area`.
fn assert_profile(expr: &str, regions: usize, area: f64) {
    let m = metrics(&format!("result = extrude({expr}, 1)\n"));
    assert_eq!(m.solids as usize, regions, "{expr}");
    assert_close(m.volume, area);
}

#[test]
fn plate_minus_a_union_of_two_separate_circles() {
    let m = metrics(
        "tools = circle(3) + circle(3, at=[12, 0])\n\
         result = extrude(rect(40, 40, center=true) - tools, 2)\n",
    );
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 2.0 * (1600.0 - 2.0 * PI * 9.0));
}

#[test]
fn chains_of_three_and_four_separate_circles() {
    let three = "circle(3) + circle(3, at=[12, 0]) + circle(3, at=[0, 12])";
    let four = format!("{three} + circle(3, at=[-12, 0])");
    assert_profile(three, 3, 3.0 * PI * 9.0);
    assert_profile(&four, 4, 4.0 * PI * 9.0);
    assert_profile(
        &format!("rect(40, 40, center=true) - ({three})"),
        1,
        1600.0 - 27.0 * PI,
    );
    assert_profile(
        &format!("rect(40, 40, center=true) - ({four})"),
        1,
        1600.0 - 36.0 * PI,
    );
}

#[test]
fn a_bar_joins_two_circles_in_every_order() {
    let area = 18.0 * PI + 24.0 - 2.0 * (8.0f64.sqrt() + 9.0 * (1.0f64 / 3.0).asin());
    let (a, b, bar) = (
        "circle(3)",
        "circle(3, at=[12, 0])",
        "rect(12, 2, at=[6, 0])",
    );
    for [x, y, z] in [
        [a, b, bar],
        [b, a, bar],
        [a, bar, b],
        [bar, a, b],
        [bar, b, a],
    ] {
        assert_profile(&format!("{x} + {y} + {z}"), 1, area);
        assert_profile(&format!("{x} + ({y} + {z})"), 1, area);
        assert_profile(&format!("group([{x}, {y}, {z}])"), 1, area);
    }
}

#[test]
fn a_member_may_join_one_region_and_leave_the_other_apart() {
    // The 5 × 5 square shares the edge x = 10 with the first 10 × 10 square only.
    assert_profile(
        "rect(10, 10) + rect(10, 10, at=[35, 5]) + rect(5, 5, at=[12.5, 5])",
        2,
        225.0,
    );
}

#[test]
fn squares_that_meet_at_a_corner_are_two_regions() {
    assert_profile("rect(10, 10) + rect(10, 10, at=[15, 15])", 2, 200.0);
}

#[test]
fn separate_profiles_with_opposite_normals() {
    // A circle at the origin is the same disk on both sides of the plane.
    assert_profile(
        "circle(3) + circle(3, plane=plane([20, 0, 0], -Z))",
        2,
        18.0 * PI,
    );
}

#[test]
fn group_of_profiles_is_their_union() {
    let m = metrics(
        "tools = group([circle(3), circle(3, at=[12, 0]), circle(3, at=[0, 12])])\n\
         result = extrude(rect(40, 40, center=true) - tools, 2)\n",
    );
    assert_eq!(m.solids, 1);
    assert_close(m.volume, 2.0 * (1600.0 - 27.0 * PI));
    assert_profile("group([circle(3), circle(3, at=[20, 0])])", 2, 18.0 * PI);
    assert_profile("group([circle(3)])", 1, 9.0 * PI);
}

#[test]
fn group_of_profiles_and_solids_is_an_error_at_the_wrong_item() {
    let e = err("result = extrude(group([circle(3), box(1, 1, 1)]), 2)\n");
    assert_eq!((e.line, e.col), (1, 36), "{e}");
    assert_mentions_all(&e, &["group", "profile", "shape"]);
    let e = err("result = group([box(1, 1, 1), circle(3)])\n");
    assert_eq!((e.line, e.col), (1, 31), "{e}");
    assert_mentions_all(&e, &["group", "profile", "shape", "mix"]);
    let e = err("q = group([circle(3), 5])\n");
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions_all(&e, &["group", "profile", "number"]);
}

#[test]
fn group_of_profiles_on_different_planes_is_an_error_at_the_item() {
    let e = err("q = group([circle(3), circle(3, plane=XZ)])\n");
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions_all(&e, &["group", "different planes"]);
}

#[test]
fn extrude_of_separate_circles_shows_two_solids() {
    let src = "result = extrude(circle(3) + circle(3, at=[20, 0]), 2)\n";
    let m = metrics(src);
    assert_eq!(m.solids, 2);
    assert_close(m.volume, 36.0 * PI);
    let text = Session::new(&OcctKernel).eval(src).unwrap();
    assert!(text.contains("2 solids"), "{text}");
}

#[test]
fn one_region_operations_name_the_region_count() {
    for (line, col, op) in [
        ("result = extrude(s.fillet2d(1), 1)", 20, "fillet2d"),
        ("result = extrude(offset2d(s, 1), 1)", 18, "offset2d"),
        ("result = revolve(s.move(9, 0, 0), axis=Y)", 10, "revolve"),
        (
            "result = sweep(s, path3d([[0, 0, 0], [0, 0, 20]]))",
            10,
            "sweep",
        ),
        (
            "result = loft([s, circle(3, plane=XY.offset(10))])",
            16,
            "loft",
        ),
        (
            "result = extrude(hull([s, circle(3, at=[50, 0])]), 1)",
            24,
            "hull",
        ),
    ] {
        let e = err(&format!("s = circle(3) + circle(3, at=[20, 0])\n{line}\n"));
        assert_eq!((e.line, e.col), (2, col), "{e}");
        assert_mentions_all(&e, &[op, "2 separate regions", "one region"]);
    }
}
