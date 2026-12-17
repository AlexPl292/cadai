//! T055 acceptance checks: trigonometric and angle number functions.
//!
//! Provenance of expected values: closed-form identities, written next to each value
//! (sin 30° = 1/2, cos 60° = 1/2, tan 45° = 1, atan2(1, 1) = 45°, π rad = 180°, ...).
//! A number is read back as the x offset of a moved unit box: `box(1, 1, 1).move(v, 0, 0)`
//! has bbox min x = v (box corner at the origin, `grammar/cad.ebnf`).
//! Bolt-circle plate: volume = plate − 3 through cylinders, 100·100·10 − 3·π·4²·10.

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

/// The value of the number expression `expr`.
fn num(expr: &str) -> f64 {
    metrics(&format!("result = box(1, 1, 1).move({expr}, 0, 0)\n"))
        .bbox
        .min[0]
}

fn assert_num(expr: &str, want: f64) {
    let got = num(expr);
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

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = e.to_string();
    for w in words {
        assert!(text.contains(w), "error {text:?} does not mention {w:?}");
    }
}

// ---- values -----------------------------------------------------------------------------

#[test]
fn sin_cos_tan_take_degrees() {
    assert_num("sin(30)", 0.5); // sin 30° = 1/2
    assert_num("sin(90)", 1.0); // sin 90° = 1
    assert_num("sin(-30)", -0.5); // odd function
    assert_num("cos(60)", 0.5); // cos 60° = 1/2
    assert_num("cos(0)", 1.0);
    assert_num("cos(120)", -0.5); // cos 120° = −1/2
    assert_num("tan(45)", 1.0); // tan 45° = 1
    assert_num("tan(-45)", -1.0);
    assert_num("tan(60)", 3f64.sqrt()); // tan 60° = √3
}

#[test]
fn multiples_of_90_degrees_are_exact() {
    // A point at r·sin(180) must land on the axis, not 1e-15 off it.
    assert_eq!(num("sin(180)"), 0.0); // sin 180° = 0
    assert_eq!(num("cos(90)"), 0.0); // cos 90° = 0
    assert_eq!(num("cos(270)"), 0.0);
    assert_eq!(num("sin(360)"), 0.0);
    assert_eq!(num("tan(180)"), 0.0); // tan 180° = 0
}

#[test]
fn inverse_functions_return_degrees() {
    assert_num("asin(0.5)", 30.0); // sin 30° = 1/2
    assert_num("acos(0.5)", 60.0); // cos 60° = 1/2
    assert_num("acos(-1)", 180.0);
    assert_num("atan(1)", 45.0); // tan 45° = 1
    assert_num("atan(-1)", -45.0);
    assert_num("atan2(1, 1)", 45.0); // direction (1, 1)
    assert_num("atan2(1, -1)", 135.0); // direction (−1, 1), second quadrant
    assert_num("atan2(-1, 0)", -90.0); // direction (0, −1)
                                       // Round-off just above 1 still works: (√2/2)·√2 = 1 → 90°.
    assert_num("asin(sqrt(2) / 2 * sqrt(2))", 90.0);
}

#[test]
fn angle_unit_conversion() {
    assert_num("radians(180)", PI); // 180° = π rad
    assert_num("degrees(pi)", 180.0);
    assert_num("degrees(radians(37))", 37.0);
}

#[test]
fn rounding_and_power() {
    assert_num("round(2.5)", 3.0); // half away from zero
    assert_num("round(-2.5)", -3.0);
    assert_num("round(1.23456, 2)", 1.23);
    assert_num("round(1.005, 0)", 1.0);
    assert_num("floor(2.7)", 2.0);
    assert_num("floor(-2.2)", -3.0);
    assert_num("ceil(2.2)", 3.0);
    assert_num("ceil(-2.7)", -2.0);
    assert_num("pow(2, 10)", 1024.0); // 2^10
    assert_num("pow(9, 0.5)", 3.0); // √9
    assert_num("pow(2, -1)", 0.5);
}

#[test]
fn keyword_forms() {
    assert_num("round(1.23456, digits=3)", 1.235);
    assert_num("round(x=-1.6)", -2.0);
    assert_num("atan2(y=1, x=0)", 90.0);
    assert_num("pow(x=3, y=2)", 9.0);
}

#[test]
fn round_of_edges_is_still_a_fillet() {
    // `round` is also a fillet alias. A fillet removes material: volume < 10·10·10.
    for src in [
        "b = box(10, 10, 10)\nresult = b.edges(\"|Z\").round(1)",
        "b = box(10, 10, 10)\nresult = round(b.edges(\"|Z\"), 1)",
        "b = box(10, 10, 10)\nresult = round(b, b.edges(\"|Z\"), 1)",
    ] {
        // 4 vertical edges, r = 1, length 10: each removes (1 − π/4)·1²·10.
        let want = 1000.0 - 4.0 * (1.0 - PI / 4.0) * 10.0;
        let v = metrics(src).volume;
        assert!(
            (v - want).abs() <= 1e-6 * want,
            "{src}: {v}, expected {want}"
        );
    }
}

// ---- end to end -------------------------------------------------------------------------

#[test]
fn three_holes_on_a_bolt_circle() {
    let src = "\
plate = box(100, 100, 10)
r = 30
cx = 50
cy = 50
a = 90
result = plate.hole(plate.face(\">Z\"), at=[
  [cx + r * cos(a), cy + r * sin(a), 10],
  [cx + r * cos(a + 120), cy + r * sin(a + 120), 10],
  [cx + r * cos(a + 240), cy + r * sin(a + 240), 10]], diameter=8, through=true)
";
    let m = metrics(src);
    assert!(m.valid);
    // 100·100·10 − 3·π·4²·10.
    let want = 100_000.0 - 3.0 * PI * 16.0 * 10.0;
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume {}, expected {want}",
        m.volume
    );
    // 6 plate planes + 3 hole cylinders.
    assert_eq!(m.face_types.cylinder, 3);
}

// ---- errors -----------------------------------------------------------------------------

#[test]
fn asin_and_acos_outside_the_domain() {
    let e = err("x = 1\nresult = box(1, 1, 1).move(asin(2), 0, 0)");
    assert_eq!((e.line, e.col), (2, 28));
    assert_mentions(&e, &["asin", "2", "-1", "1"]);
    let e = err("result = box(1, 1, 1).move(acos(-1.5), 0, 0)");
    assert_eq!((e.line, e.col), (1, 28));
    assert_mentions(&e, &["acos", "-1.5"]);
}

#[test]
fn tan_of_90_is_undefined() {
    for a in ["90", "270", "-90", "450"] {
        let e = err(&format!("result = box(1, 1, 1).move(tan({a}), 0, 0)"));
        assert_eq!((e.line, e.col), (1, 28), "tan({a})");
        assert_mentions(&e, &["tan", "undefined"]);
    }
}

#[test]
fn atan2_of_the_zero_vector() {
    let e = err("result = box(1, 1, 1).move(atan2(0, 0), 0, 0)");
    assert_eq!((e.line, e.col), (1, 28));
    assert_mentions(&e, &["atan2"]);
}

#[test]
fn pow_with_a_non_real_result() {
    let e = err("result = box(1, 1, 1).move(pow(-8, 1 / 3), 0, 0)");
    assert_eq!((e.line, e.col), (1, 28));
    assert_mentions(&e, &["pow"]);
    let e = err("result = box(1, 1, 1).move(pow(0, -1), 0, 0)");
    assert_mentions(&e, &["pow"]);
}

#[test]
fn round_digits_must_be_a_small_whole_number() {
    let e = err("result = box(1, 1, 1).move(round(1.5, 0.5), 0, 0)");
    assert_mentions(&e, &["round", "digits"]);
    let e = err("result = box(1, 1, 1).move(round(1.5, -1), 0, 0)");
    assert_mentions(&e, &["round", "digits"]);
}

#[test]
fn wrong_argument_count() {
    let e = err("result = box(1, 1, 1).move(sin(1, 2), 0, 0)");
    assert_eq!((e.line, e.col), (1, 28));
    assert_mentions(&e, &["sin", "1"]);
    let e = err("result = box(1, 1, 1).move(atan2(1), 0, 0)");
    assert_eq!((e.line, e.col), (1, 28));
    assert_mentions(&e, &["atan2", "2"]);
    let e = err("result = box(1, 1, 1).move(pow(2), 0, 0)");
    assert_mentions(&e, &["pow"]);
}

#[test]
fn non_number_argument() {
    let e = err("result = box(1, 1, 1).move(cos(box(1, 1, 1)), 0, 0)");
    assert_eq!(e.line, 1);
    assert_mentions(&e, &["cos", "number", "shape"]);
    let e = err("result = box(1, 1, 1).move(floor(true), 0, 0)");
    assert_mentions(&e, &["floor", "number"]);
}

// ---- review checks ----------------------------------------------------------------------

#[test]
fn tiny_negative_angle_is_near_zero_degrees() {
    // 0.3 − 0.1·3 = −5.6e-17 in f64: an angle of about 0°, so sin ≈ 0, cos ≈ 1, tan ≈ 0.
    let a = "(0.3 - 0.1 * 3)";
    assert_num(&format!("sin({a})"), 0.0);
    assert_num(&format!("cos({a})"), 1.0);
    assert_num(&format!("tan({a})"), 0.0);
}

#[test]
fn round_of_a_huge_number_stays_finite() {
    // 1e300 is already a whole number at 15 digits: round returns it, ratio 1 → unit box.
    let v = metrics("result = box(round(1e300, 15) / 1e300, 1, 1)").volume;
    assert!((v - 1.0).abs() < 1e-9, "volume {v}, expected 1");
}

#[test]
fn round_of_a_non_shape_names_the_number_function() {
    let e = err("result = box(1, 1, 1).move(round(true), 0, 0)");
    assert_mentions(&e, &["round", "number"]);
}
