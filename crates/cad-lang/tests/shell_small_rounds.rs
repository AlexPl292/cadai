//! T097 acceptance checks: shell a part whose convex rounds are not larger than the wall.
//!
//! Provenance (analytic): a CAD shell of a part with convex rounds of radius r ≤ t has
//! sharp inner corners (the inward offset of the round collapses to its axis), so the
//! cavity is the inward offset of the sharp part.
//! - Box 60 × 40 × 20 with R r vertical corners, open top, t = 4: outer prism area
//!   2400 − (4 − π)r², cavity 52 × 32 × 16. V(r) = 20·(2400 − (4 − π)r²) − 16·52·32.
//! - Box 60 × 40 × 20 with every edge R3, open top, t = 4: outer volume
//!   abc − (4 − π)r²((a − 2r) + (b − 2r) + (c − 2r)) − (8 − 4π/3)r³ (12 quarter-round
//!   edges, 8 sphere octant corners), cavity 52 × 32 × 16.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const PI: f64 = std::f64::consts::PI;

fn rounded_box(r: f64, t: f64) -> String {
    format!(
        "b = extrude(rect(60, 40, center=true).fillet2d({r}), 20)\n\
         result = b.shell(b.faces(\">Z\"), {t})\n"
    )
}

fn volume_of(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid solid");
    OcctKernel.volume(m.result()).unwrap()
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

fn v_corners(r: f64) -> f64 {
    20.0 * (2400.0 - (4.0 - PI) * r * r) - 16.0 * 52.0 * 32.0
}

#[test]
fn corner_rounds_equal_to_the_wall_shell_like_the_formula() {
    let v = volume_of(&rounded_box(4.0, 4.0));
    let expected = v_corners(4.0); // 21101.30964914873
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
}

#[test]
fn corner_rounds_smaller_than_the_wall_shell_like_the_formula() {
    let v = volume_of(&rounded_box(3.0, 4.0));
    let expected = v_corners(3.0); // 21221.486677646157
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
}

#[test]
fn every_edge_rounded_smaller_than_the_wall_shells_like_the_formula() {
    let src = "b = box(60, 40, 20, center=true)\n\
               c = b.fillet(b.edges(), 3)\n\
               result = c.shell(c.faces(\">Z\"), 4)\n";
    let v = volume_of(src);
    let (a, b, c, r) = (60.0, 40.0, 20.0, 3.0);
    let outer = a * b * c
        - (4.0 - PI) * r * r * ((a - 2.0 * r) + (b - 2.0 * r) + (c - 2.0 * r))
        - (8.0 - 4.0 * PI / 3.0) * r * r * r;
    let expected = outer - 52.0 * 32.0 * 16.0; // 20485.0794...
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
}

#[test]
fn a_shell_too_thick_for_the_part_keeps_the_too_large_message() {
    let e = err(&rounded_box(4.0, 25.0));
    assert!(e.message.contains("too large"), "too large: {e}");
}

#[test]
fn rounds_larger_than_the_wall_shell_as_before() {
    // r = 5 > t: the cavity corners are rounds of radius 1 (analytic offset).
    let v = volume_of(&rounded_box(5.0, 4.0));
    let outer = 20.0 * (2400.0 - (4.0 - PI) * 25.0);
    let cavity = 16.0 * (52.0 * 32.0 - (4.0 - PI) * 1.0);
    let expected = outer - cavity;
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
}
