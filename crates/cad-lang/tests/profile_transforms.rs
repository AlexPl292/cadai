//! T070 acceptance checks: `move`, `rotate` and `mirror` take a profile and return a profile
//! on the transformed plane.
//!
//! Provenance of expected values: analytic.
//! - rect 10 × 20 is corner-anchored at the plane origin (spec): area 200, extruded by 3 →
//!   volume 600.
//! - Rotation by +90° about X (right-hand rule) maps (x, y, z) → (x, -z, y): the XY rect goes
//!   to x 0..10, y 0, z 0..20 and the normal +Z goes to -Y, so an extrusion by 3 fills
//!   y -3..0.
//! - Rotation by +90° about Z maps (x, y) → (-y, x): rect 10 × 20 → x -20..0, y 0..10.
//! - Mirror about XY maps z → -z: the normal +Z goes to -Z; circle r 5 extruded by 2 fills
//!   z -2..0, volume 25π·2 = 50π.
//! - Ring r 10 / r 4: area π(100 − 16) = 84π; extruded by h → 84π·h.
//! - Window rect 30 × 20 with corners rounded r 5: area 600 − (4 − π)·25. A pocket of depth
//!   d removes that area times d.
//! - rect 10 × 10 ∪ circle r 3 centred on its right edge midpoint: 100 + 9π/2.
//! - rect 10 × 20 mirrored about YZ with keep=true: x -10..10, y 0..20, area 400.
//! - rect 10 × 20 grown by 1 with round joins: 200 + 60·1 + π.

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

fn assert_bbox(m: &Metrics, min: [f64; 3], max: [f64; 3]) {
    for i in 0..3 {
        assert!(
            (m.bbox.min[i] - min[i]).abs() <= 1e-6 && (m.bbox.max[i] - max[i]).abs() <= 1e-6,
            "bbox {:?}..{:?}, expected {min:?}..{max:?}",
            m.bbox.min,
            m.bbox.max
        );
    }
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

fn window_area() -> f64 {
    600.0 - (4.0 - PI) * 25.0
}

#[test]
fn moved_profile_extrudes_from_the_new_plane() {
    let m = metrics("result = extrude(rect(10, 20).move(0, 0, 5), 3)\n");
    assert_close(m.volume, 600.0);
    assert_bbox(&m, [0.0, 0.0, 5.0], [10.0, 20.0, 8.0]);
}

#[test]
fn move_takes_a_vector_and_the_function_form() {
    let m = metrics("result = extrude(move(rect(10, 20), [1, 2, 5]), 3)\n");
    assert_close(m.volume, 600.0);
    assert_bbox(&m, [1.0, 2.0, 5.0], [11.0, 22.0, 8.0]);
}

#[test]
fn rotated_profile_turns_its_normal() {
    let m = metrics("result = extrude(rect(10, 20).rotate(90, X), 3)\n");
    assert_close(m.volume, 600.0);
    assert_bbox(&m, [0.0, -3.0, 0.0], [10.0, 0.0, 20.0]);
}

#[test]
fn profile_rotated_in_its_plane_stays_on_the_plane() {
    let m = metrics("result = extrude(rect(10, 20).rotate(90), 3)\n");
    assert_close(m.volume, 600.0);
    assert_bbox(&m, [-20.0, 0.0, 0.0], [0.0, 10.0, 3.0]);
}

#[test]
fn mirrored_profile_flips_its_normal() {
    let m = metrics("result = extrude(circle(5).mirror(XY), 2)\n");
    assert_close(m.volume, 50.0 * PI);
    assert_bbox(&m, [-5.0, -5.0, -2.0], [5.0, 5.0, 0.0]);
}

#[test]
fn moved_profile_keeps_its_hole() {
    let m = metrics("result = extrude((circle(10) - circle(4)).move(5, 5, 7), 2)\n");
    assert_close(m.volume, 84.0 * PI * 2.0);
    assert_bbox(&m, [-5.0, -5.0, 7.0], [15.0, 15.0, 9.0]);
}

#[test]
fn pocket_with_a_moved_window_equals_the_window_drawn_on_the_plane() {
    let moved = metrics(
        "b = box(100, 60, 20)\n\
         win = rect(30, 20).fillet2d(5)\n\
         result = b.pocket(win.move(10, 20, 20), 5)\n",
    );
    let drawn = metrics(
        "b = box(100, 60, 20)\n\
         result = b.pocket(rect(30, 20, plane=plane([10, 20, 20], Z)).fillet2d(5), 5)\n",
    );
    assert_close(moved.volume, 120000.0 - 5.0 * window_area());
    assert_close(moved.volume, drawn.volume);
    assert_close(moved.area, drawn.area);
}

#[test]
fn window_pocketed_from_top_and_bottom_with_one_profile() {
    let m = metrics(
        "b = box(100, 60, 20)\n\
         win = rect(30, 20).fillet2d(5).move(10, 20, 0)\n\
         top = b.pocket(win.move(0, 0, 20), 5)\n\
         result = top.pocket(win.mirror(XY), 5)\n",
    );
    assert_close(m.volume, 120000.0 - 10.0 * window_area());
    assert_bbox(&m, [0.0, 0.0, 0.0], [100.0, 60.0, 20.0]);
}

#[test]
fn moved_profile_combines_with_a_profile_drawn_on_the_target_plane() {
    let m = metrics(
        "p = XY.offset(5)\n\
         result = extrude(rect(10, 10).move(0, 0, 5) + circle(3, at=[10, 5], plane=p), 1)\n",
    );
    assert_close(m.volume, 100.0 + 4.5 * PI);
    assert_bbox(&m, [0.0, 0.0, 5.0], [13.0, 10.0, 6.0]);
}

#[test]
fn offset_of_a_moved_profile_works_in_the_new_plane() {
    let m = metrics("result = extrude(rect(10, 20).move(0, 0, 5).offset2d(1), 1)\n");
    assert_close(m.volume, 260.0 + PI);
    assert_bbox(&m, [-1.0, -1.0, 5.0], [11.0, 21.0, 6.0]);
}

#[test]
fn mirror_keep_joins_a_profile_and_its_image_in_the_same_plane() {
    let m = metrics("result = extrude(rect(10, 20).mirror(YZ, keep=true), 1)\n");
    assert_close(m.volume, 400.0);
    assert_bbox(&m, [-10.0, 0.0, 0.0], [10.0, 20.0, 1.0]);
}

#[test]
fn mirror_keep_with_a_parallel_mirror_plane_is_an_error() {
    // The image of an XY profile about XY.offset(5) is on z = 10: no 2D union exists.
    let e = err("result = extrude(rect(10, 20).mirror(XY.offset(5), keep=true), 1)\n");
    assert_eq!((e.line, e.col), (1, 52), "error at `keep=`: {e}");
    assert_mentions_all(&e, &["keep", "plane", "perpendicular"]);
}

#[test]
fn mirror_keep_with_a_disjoint_image_is_an_error() {
    let e = err("result = extrude(mirror(rect(10, 20, plane=plane([5, 0, 0], Z)), YZ, true), 1)\n");
    // The image (x -15..-5) does not touch the profile (x 5..15): the error is the union
    // failure of `keep=true`, not a type error.
    assert_mentions_all(&e, &["mirror", "keep", "touch"]);
    assert!(!e.message.contains("must be a shape"), "{e}");
}
