//! T099 acceptance checks: a failed shell names the real obstacle, not "too large".
//!
//! Provenance (analytic, derived in the T099 Research):
//! - Smooth open face: box 60 × 40 × 20 with R4 vertical corners, hollowed by a cavity cut
//!   x ±26, y −20..16, z 4..16: V = 20·(2400 − (4 − π)·4²) − 52·36·12.
//! - Pin: box 60 × 40 × 20 with R5 vertical corners shelled 4 open at the bottom (inner
//!   corners R1, cavity 52 × 32 × 16), then a pin R2 × 10 on top:
//!   V = 20·(2400 − (4 − π)·5²) − 16·(52·32 − (4 − π)·1²) + π·2²·10.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const PI: f64 = std::f64::consts::PI;

/// A non-planar open face (the torus of a rounded cylinder top) that joins the side
/// smoothly. T102 shells planar faces joined smoothly, so the failing input is a round one.
const SMOOTH_OPEN: &str = "c = cylinder(10, 20)\n\
                           d = c.fillet(c.edges(\">Z\"), 3)\n\
                           result = d.shell(d.faces(type=\"torus\"), 1)\n";

const PIN: &str = "b = extrude(rect(60, 40, center=true).fillet2d(5), 20)\n\
                   p = cylinder(2, 10).move(0, 0, 20)\n\
                   u = b + p\n\
                   result = u.shell(u.faces(\"<Z\"), 4)\n";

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

#[test]
fn open_face_joined_smoothly_to_a_round_is_named() {
    let e = err(SMOOTH_OPEN);
    let text = e.to_string();
    assert!(!text.contains("too large"), "no false cause: {text}");
    assert!(text.contains("smooth"), "names the smooth join: {text}");
    // The kept face it joins: the side cylinder R10, z 0..17, centre of mass at z 8.5.
    assert!(text.contains("radius 10"), "names the face radius: {text}");
    assert!(text.contains("8.5"), "names the face place: {text}");
    assert!(
        e.hint.contains("cavity"),
        "hint gives the cavity cut: {}",
        e.hint
    );
}

#[test]
fn cavity_cut_from_the_smooth_open_face_hint_works() {
    let src = "b = extrude(rect(60, 40, center=true).fillet2d(4), 20)\n\
               result = b - box(52, 40, 12, center=true).move(0, -4, 10)\n";
    let v = volume_of(src);
    let expected = 20.0 * (2400.0 - (4.0 - PI) * 16.0) - 52.0 * 36.0 * 12.0; // 25261.30964914873
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
}

#[test]
fn pin_not_larger_than_the_wall_is_named() {
    let e = err(PIN);
    let text = e.to_string();
    assert!(!text.contains("too large"), "no false cause: {text}");
    assert!(text.contains("cylinder"), "names the pin face: {text}");
    assert!(text.contains("radius 2"), "names the pin radius: {text}");
    assert!(text.contains("(0, 0, "), "names the pin place: {text}");
    assert!(
        text.contains("not larger than the thickness 4"),
        "says r <= t: {text}"
    );
    assert!(
        e.hint.contains("after"),
        "hint: add it after the shell: {}",
        e.hint
    );
}

#[test]
fn shell_first_then_add_the_pin_hint_works() {
    let src = "b = extrude(rect(60, 40, center=true).fillet2d(5), 20)\n\
               p = cylinder(2, 10).move(0, 0, 20)\n\
               result = b.shell(b.faces(\"<Z\"), 4) + p\n";
    let v = volume_of(src);
    let expected =
        20.0 * (2400.0 - (4.0 - PI) * 25.0) - 16.0 * (52.0 * 32.0 - (4.0 - PI)) + PI * 4.0 * 10.0; // 21086.22...
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
}

#[test]
fn walls_that_really_meet_keep_the_too_large_message() {
    let e = err("b = extrude(rect(60, 40, center=true).fillet2d(4), 20)\n\
                 result = b.shell(b.faces(\">Z\"), 25)\n");
    assert!(e.to_string().contains("too large"), "too large: {e}");
}

/// Review finding: R2 corners shell fine at t 4 without the rib (the fallback remakes
/// them), so they are never blamed. The 2-wide rib stays solid: the cavity is the set of
/// points at least 4 from every kept face (arc joins). Analytic: solid
/// 20·(2400 − (4 − π)·2²) + 2·30·10; cavity 52·32·16 plus the bump under the rib,
/// ∫∫ over the rib footprint of (4 − √(16 − h²)) with h the distance to the footprint edge
/// = 2.43957 (midpoint rule, 2000² cells); shell 21904.88784.
#[test]
fn small_rounds_that_are_not_the_cause_are_not_blamed() {
    let v = volume_of(
        "b = extrude(rect(60, 40, center=true).fillet2d(2), 20)\n\
         r = box(2, 30, 10, center=true).move(0, 0, 25)\n\
         u = b + r\n\
         result = u.shell(u.faces(\"<Z\"), 4)\n",
    );
    let solid = 20.0 * (2400.0 - (4.0 - PI) * 4.0) + 600.0;
    let expected = solid - 52.0 * 32.0 * 16.0 - 2.4395745746;
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
}
