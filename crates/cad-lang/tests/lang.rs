//! T005 acceptance checks: model language v0 parser and evaluator.
//!
//! Provenance of expected values: analytic. Box volume = dx·dy·dz, cylinder πr²h,
//! cone πh(r1² + r1·r2 + r2²)/3; bounding boxes follow from the placement rules in
//! `grammar/cad.ebnf` (box corner at the origin, cylinder/cone on z = 0, sphere centered,
//! `center=true` centers on all axes) and rigid motions of those boxes.

use std::f64::consts::PI;
use std::fs;
use std::panic;
use std::path::{Path, PathBuf};

use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, parse, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn result_metrics(src: &str) -> Metrics {
    OcctKernel.metrics(ok(src).result()).unwrap()
}

fn volume(src: &str) -> f64 {
    result_metrics(src).volume
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(
                !e.hint.trim().is_empty(),
                "error without a hint for {src:?}: {e}"
            );
            assert!(e.line >= 1 && e.col >= 1, "position not 1-based: {e:?}");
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
            (m.bbox.min[i] - min[i]).abs() < 1e-5 && (m.bbox.max[i] - max[i]).abs() < 1e-5,
            "bbox {:?}..{:?}, expected {min:?}..{max:?}",
            m.bbox.min,
            m.bbox.max
        );
    }
}

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = e.to_string();
    for w in words {
        assert!(text.contains(w), "error {text:?} does not mention {w:?}");
    }
}

// ---- primitives, expressions, variables -------------------------------------------------

#[test]
fn box_volume() {
    assert_close(volume("result = box(2, 3, 4)"), 24.0);
}

#[test]
fn primitive_volumes() {
    assert_close(volume("result = cylinder(2, 3)"), PI * 4.0 * 3.0);
    assert_close(volume("result = sphere(2)"), 4.0 / 3.0 * PI * 8.0);
    // Frustum r1 = 2, r2 = 1, h = 3: π·3·(4 + 2 + 1)/3 = 7π.
    assert_close(volume("result = cone(2, 1, 3)"), 7.0 * PI);
}

#[test]
fn arithmetic_precedence_and_variables() {
    assert_close(volume("w = 2 * 3 - 1\nresult = box(w, 1, 1)"), 5.0);
    assert_close(volume("result = box(1 + 2 * 3, 1, 1)"), 7.0);
    assert_close(volume("result = box((1 + 2) * 3, 1, 1)"), 9.0);
    assert_close(volume("result = box(-(-2), 1, 1)"), 2.0);
    assert_close(volume("result = box(9 / 2 - 1.5, 1, 1)"), 3.0);
    assert_close(volume("a = 2\nb = a * a\nresult = box(a, b, 0.5)"), 4.0);
}

#[test]
fn math_constants_and_functions() {
    assert_close(volume("result = box(sqrt(16), 1, 1)"), 4.0);
    assert_close(volume("result = box(abs(-3), max(1, 2), min(5, 0.5))"), 3.0);
    assert_close(volume("result = box(pi, 1, 1)"), PI);
}

#[test]
fn keyword_arguments_and_aliases() {
    assert_close(volume("result = cylinder(r=1, h=2)"), 2.0 * PI);
    assert_close(volume("result = cylinder(radius=1, height=2)"), 2.0 * PI);
    assert_close(volume("result = Box(2, 3, 4)"), 24.0);
    assert_close(volume("result = cube(2, 3, 4)"), 24.0);
    assert_close(volume("result = cyl(1, 2)"), 2.0 * PI);
}

#[test]
fn comments_and_blank_lines() {
    let src = "# a plate\n\n  \nw = 2 # width\nresult = box(w, 2, 2)  # done\n";
    assert_close(volume(src), 8.0);
}

// ---- placement and transforms -----------------------------------------------------------

#[test]
fn default_placement() {
    assert_bbox(
        &result_metrics("result = box(1, 2, 3)"),
        [0.0, 0.0, 0.0],
        [1.0, 2.0, 3.0],
    );
    assert_bbox(
        &result_metrics("result = cylinder(1, 2)"),
        [-1.0, -1.0, 0.0],
        [1.0, 1.0, 2.0],
    );
}

#[test]
fn center_true_centers_all_axes() {
    assert_bbox(
        &result_metrics("result = box(2, 4, 6, center=true)"),
        [-1.0, -2.0, -3.0],
        [1.0, 2.0, 3.0],
    );
    assert_bbox(
        &result_metrics("result = cylinder(1, 2, center=True)"),
        [-1.0, -1.0, -1.0],
        [1.0, 1.0, 1.0],
    );
}

#[test]
fn move_by_numbers_vector_method_and_alias() {
    for src in [
        "result = move(box(1, 1, 1), 1, 2, 3)",
        "result = move(box(1, 1, 1), [1, 2, 3])",
        "result = box(1, 1, 1).move(1, 2, 3)",
        "result = box(1, 1, 1).translate([1, 2, 3])",
    ] {
        assert_bbox(&result_metrics(src), [1.0, 2.0, 3.0], [2.0, 3.0, 4.0]);
    }
}

#[test]
fn rotate_defaults_to_z_axis_through_origin() {
    // Box [0,2]×[0,1]×[0,1] rotated +90° about Z: (x, y) → (−y, x).
    assert_bbox(
        &result_metrics("result = box(2, 1, 1).rotate(90)"),
        [-1.0, 0.0, 0.0],
        [0.0, 2.0, 1.0],
    );
    // About X by +90°: (y, z) → (−z, y).
    assert_bbox(
        &result_metrics("result = rotate(box(2, 1, 1), 90, axis=X)"),
        [0.0, -1.0, 0.0],
        [2.0, 0.0, 1.0],
    );
    // About the Z axis through (1, 0, 0) by 180°: x → 2 − x, y → −y.
    assert_bbox(
        &result_metrics("result = box(2, 1, 1).rotate(180, axis=[0, 0, 1], origin=[1, 0, 0])"),
        [0.0, -1.0, 0.0],
        [2.0, 0.0, 1.0],
    );
}

// ---- booleans ---------------------------------------------------------------------------

#[test]
fn boolean_operators() {
    assert_close(volume("result = box(2, 2, 2) - box(1, 1, 1)"), 7.0);
    assert_close(volume("result = box(2, 2, 2) & box(1, 1, 1)"), 1.0);
    assert_close(
        volume("result = box(2, 2, 2) + box(2, 2, 2).move(1, 0, 0)"),
        12.0,
    );
    // Left associative: (8 − 1) − 1.
    assert_close(
        volume("result = box(2, 2, 2) - box(1, 1, 1) - box(1, 1, 1).move(1, 1, 1)"),
        6.0,
    );
}

#[test]
fn boolean_functions_and_aliases() {
    let a = "a = box(2, 2, 2)\nb = box(1, 1, 1)\n";
    assert_close(volume(&format!("{a}result = difference(a, b)")), 7.0);
    assert_close(volume(&format!("{a}result = cut(a, b)")), 7.0);
    assert_close(volume(&format!("{a}result = a.cut(b)")), 7.0);
    assert_close(volume(&format!("{a}result = intersection(a, b)")), 1.0);
    assert_close(volume(&format!("{a}result = intersect(a, b)")), 1.0);
    assert_close(
        volume(&format!("{a}result = union(a, b.move(2, 0, 0))")),
        9.0,
    );
    assert_close(
        volume(&format!("{a}result = fuse(a, b.move(2, 0, 0))")),
        9.0,
    );
}

// ---- named parts and result ---------------------------------------------------------------

#[test]
fn result_variable_wins() {
    let m = ok("result = box(1, 1, 1)\nother = box(2, 2, 2)");
    assert_eq!(m.result_name, "result");
    assert_close(OcctKernel.volume(m.result()).unwrap(), 1.0);
}

#[test]
fn last_shape_is_result_without_result_variable() {
    let m = ok("a = box(1, 1, 1)\nb = box(2, 2, 2)\nn = 5");
    assert_eq!(m.result_name, "b");
    assert_close(OcctKernel.volume(m.result()).unwrap(), 8.0);
}

#[test]
fn parts_are_named_shapes_in_order() {
    let m = ok("w = 2\nplate = box(w, 2, 1)\nhole = cylinder(0.5, 1)\nplate = plate - hole");
    let names: Vec<&str> = m.parts.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["plate", "hole"]);
    // `plate` holds its final value. The hole axis is the box corner edge (x = y = 0), so
    // only the quadrant x, y ≥ 0 of the cylinder cuts: 4 − (π·0.5²·1)/4 = 4 − π/16.
    assert_close(OcctKernel.volume(&m.parts[0].1).unwrap(), 4.0 - PI / 16.0);
}

// ---- errors ----------------------------------------------------------------------------

#[test]
fn unknown_function_is_named_with_position() {
    let e = err("x = 1\nresult = frobnicate(1)");
    assert_eq!((e.line, e.col), (2, 10));
    assert_mentions(&e, &["frobnicate"]);
}

#[test]
fn typo_in_function_suggests_the_name() {
    let e = err("result = bx(1, 2, 3)");
    assert_eq!((e.line, e.col), (1, 10));
    assert_mentions(&e, &["bx", "box"]);
    let e = err("result = cylindr(1, 2)");
    assert_mentions(&e, &["cylinder"]);
}

#[test]
fn typo_in_variable_suggests_the_name() {
    let e = err("plate = box(1, 1, 1)\nresult = plat - box(1, 1, 1)");
    assert_eq!((e.line, e.col), (2, 10));
    assert_mentions(&e, &["plat", "plate"]);
}

#[test]
fn typo_in_keyword_suggests_the_name() {
    let e = err("result = box(1, 1, 1, centre=true)");
    assert_eq!(e.line, 1);
    assert_mentions(&e, &["centre", "center"]);
}

#[test]
fn wrong_argument_count() {
    let e = err("result = box(1, 2)");
    assert_eq!((e.line, e.col), (1, 10));
    assert_mentions(&e, &["box", "3"]);
    let e = err("result = sphere(1, 2)");
    assert_mentions(&e, &["sphere", "1"]);
}

#[test]
fn invalid_geometry_points_at_the_call() {
    let e = err("a = 1\nresult = box(0, 1, 1)");
    assert_eq!((e.line, e.col), (2, 10));
    assert_mentions(&e, &["box"]);
    let e = err("result = cone(1, 1, 2)");
    assert_mentions(&e, &["cone", "cylinder"]);
}

#[test]
fn empty_boolean_points_at_the_operator() {
    let e = err("result = box(1, 1, 1) - box(2, 2, 2).move(-0.5, -0.5, -0.5)");
    assert_eq!((e.line, e.col), (1, 23));
    assert_mentions(&e, &["difference", "empty"]);
}

#[test]
fn type_errors_name_the_argument() {
    let e = err("result = box(box(1, 1, 1), 1, 1)");
    assert_mentions(&e, &["box", "number"]);
    let e = err("result = 1 + box(1, 1, 1)");
    assert_mentions(&e, &["number", "shape"]);
    let e = err("result = box(1, 1, 1) * 2");
    assert_mentions(&e, &["move"]);
}

#[test]
fn division_by_zero() {
    let e = err("w = 0\nresult = box(1 / w, 1, 1)");
    assert_eq!(e.line, 2);
    assert_mentions(&e, &["zero"]);
}

#[test]
fn keyword_misuse() {
    err("result = box(1, 1, 1, center=true, center=false)");
    err("result = cylinder(r=1, 2)");
    let e = err("result = box(1, 1, 1, colour=1)");
    assert_mentions(&e, &["colour"]);
}

#[test]
fn parse_errors_have_positions() {
    let e = err("result = box(1, 2, 3");
    assert_eq!(e.line, 1);
    assert_mentions(&e, &[")"]);
    let e = err("a = 1\nresult = box(1, 2, 3) @ 2");
    assert_eq!((e.line, e.col), (2, 23));
    let e = err("result = box(1, , 3)");
    assert_eq!((e.line, e.col), (1, 17));
    let e = err("box(1, 2, 3)");
    assert_eq!((e.line, e.col), (1, 1));
    assert_mentions(&e, &["="]);
    let e = err("result = 1.2.3");
    assert_eq!(e.line, 1);
}

#[test]
fn parse_reports_errors_without_a_kernel() {
    assert!(parse("result = box(1, 2, 3)\nhole = cylinder(1, 2)").is_ok());
    let e = parse("result = box(1, 2,\n").unwrap_err();
    assert!(e.line >= 1);
    assert!(!e.hint.is_empty());
}

#[test]
fn no_shape_is_an_error() {
    let e = err("");
    assert_mentions(&e, &["shape"]);
    let e = err("# only a comment\nw = 3");
    assert_mentions(&e, &["shape"]);
}

#[test]
fn result_must_be_a_shape() {
    let e = err("result = 3");
    assert_eq!(e.line, 1);
    assert_mentions(&e, &["result", "shape"]);
}

#[test]
fn display_format_starts_with_position() {
    let e = err("x = 1\nresult = bx(1, 2, 3)");
    assert!(
        e.to_string().starts_with("line 2, col 10: "),
        "{}",
        e.to_string()
    );
}

#[test]
fn truncated_and_mangled_sources_never_panic() {
    let src = "w = 2 * (3 + 1)\nplate = box(w, 2, 1, center=true)\n\
               result = (plate - cylinder(r=0.5, h=1).move([1, 0, 0])).rotate(30, axis=Z)\n";
    for i in 0..=src.len() {
        for s in [&src[..i], &src[i..]] {
            let outcome = panic::catch_unwind(|| {
                let _ = eval(&OcctKernel, s);
            });
            assert!(outcome.is_ok(), "panic for source {s:?}");
        }
    }
}

// ---- grammar ---------------------------------------------------------------------------

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn grammar_files_exist() {
    for f in ["grammar/cad.ebnf", "grammar/cad.gbnf"] {
        let text = fs::read_to_string(repo().join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
        assert!(
            text.contains("statement"),
            "{f} defines no `statement` rule"
        );
    }
}

#[test]
fn grammar_examples_parse_and_evaluate() {
    let dir = repo().join("grammar/examples");
    let mut n = 0;
    for e in fs::read_dir(&dir).unwrap() {
        let path = e.unwrap().path();
        if path.extension().is_some_and(|x| x == "cad") {
            let src = fs::read_to_string(&path).unwrap();
            parse(&src).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            n += 1;
        }
    }
    assert!(
        n >= 3,
        "expected at least 3 examples in grammar/examples, found {n}"
    );
}

/// `grammar/invalid/*.cad` are the negative fixtures of the GBNF check (`grammar/check/`).
/// The parser must reject each of them, so both sides agree on the same programs.
#[test]
fn grammar_invalid_programs_are_parse_errors() {
    let dir = repo().join("grammar/invalid");
    let mut names = Vec::new();
    for e in fs::read_dir(&dir).unwrap() {
        let path = e.unwrap().path();
        if path.extension().is_some_and(|x| x == "cad") {
            let src = fs::read_to_string(&path).unwrap();
            let err = parse(&src).expect_err(&format!("{} must not parse", path.display()));
            assert!(
                !err.hint.is_empty(),
                "{}: error without a hint",
                path.display()
            );
            names.push(path.file_name().unwrap().to_string_lossy().into_owned());
        }
    }
    names.sort();
    assert_eq!(
        names,
        [
            "missing_equals.cad",
            "newline_outside_brackets.cad",
            "power_without_exponent.cad",
            "stray_at.cad",
            "unclosed_paren.cad"
        ],
        "the T015, T053 and T216 criteria name these invalid programs"
    );
}

// ---- review checks ---------------------------------------------------------------------

/// Runs `eval` on a thread with the default test stack (2 MiB); a stack overflow aborts
/// the test binary, which counts as a failure.
fn eval_on_small_stack(src: String) -> Result<(), LangError> {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(move || eval(&OcctKernel, &src).map(|_| ()))
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn long_chains_are_errors_not_stack_overflows() {
    let sum = format!("x = {}1\nresult = box(1, 1, 1)", "1 + ".repeat(5000));
    let moves = format!("result = box(1, 1, 1){}", ".move(0, 0, 0)".repeat(5000));
    for src in [sum, moves] {
        let e = eval_on_small_stack(src).expect_err("a 5000-level expression must be rejected");
        assert_eq!(e.line, 1);
        assert!(!e.hint.is_empty());
    }
    // Unary `+` is a no-op (as in Python, `++1 == 1`): a long prefix builds no tree, so it
    // may evaluate; it must only not overflow the stack.
    let plus = format!("x = {}1\nresult = box(1, 1, 1)", "+".repeat(20000));
    let _ = eval_on_small_stack(plus);
}

#[test]
fn kernel_error_hint_does_not_misdirect() {
    let e = err("result = rotate(box(1, 1, 1), 30, axis=[0, 0, 0])");
    assert_mentions(&e, &["axis"]);
    assert!(
        !e.hint.contains("metrics"),
        "hint names a missing feature: {e}"
    );
    assert!(
        !e.hint.contains("sizes or positions"),
        "hint misdirects: {e}"
    );
}

#[test]
fn vector_arithmetic_overflow_points_at_the_operator() {
    let e = err("v = [1e308, 0, 0] * 10\nresult = box(1, 1, 1).move(v)");
    assert_eq!((e.line, e.col), (1, 19));
    assert_mentions(&e, &["finite"]);
}
