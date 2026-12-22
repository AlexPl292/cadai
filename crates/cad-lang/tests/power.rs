//! T216 acceptance checks: the power operator `x ** y`, also written `x ^ y`.
//!
//! Provenance of expected values: arithmetic, written next to each value. Precedence and
//! associativity are those of Python's `**` (Python reference, "The power operator": it binds
//! tighter than a unary operator on its left, less tight than one on its right, and groups
//! from right to left).
//! A number is read back as the x offset of a moved unit box: `box(1, 1, 1).move(v, 0, 0)`
//! has bbox min x = v (box corner at the origin, `grammar/cad.ebnf`).
//! Error positions: a binary operation at its operator (parser convention).

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, parse, LangError};

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

/// Asserts the value of `expr`, written with `**`, in both spellings. `setup` holds the
/// statements before it.
fn assert_num_after(setup: &str, expr: &str, want: f64) {
    for expr in [expr.to_string(), expr.replace("**", "^")] {
        let got = metrics(&format!(
            "{setup}result = box(1, 1, 1).move({expr}, 0, 0)\n"
        ))
        .bbox
        .min[0];
        assert!(
            (got - want).abs() <= 1e-9 * want.abs().max(1.0),
            "{expr} = {got}, expected {want}"
        );
    }
}

fn assert_num(expr: &str, want: f64) {
    assert_num_after("", expr, want);
}

/// The error of `x = <expr>` after `setup` (whole lines), in both spellings of an `expr`
/// written with `**`. Each error is at the operator and has a hint.
fn errors_at_operator(setup: &str, expr: &str) -> Vec<LangError> {
    [("**", expr.to_string()), ("^", expr.replace("**", "^"))]
        .into_iter()
        .map(|(op, expr)| {
            let last = format!("x = {expr}");
            let src = format!("{setup}{last}\nresult = box(1, 1, 1)\n");
            let e = match eval(&OcctKernel, &src) {
                Ok(_) => panic!("expected an error for {src:?}"),
                Err(e) => e,
            };
            let at = (setup.lines().count() + 1, last.find(op).unwrap() + 1);
            assert_eq!((e.line, e.col), at, "{src:?}: {e}");
            assert!(!e.hint.trim().is_empty(), "no hint for {src:?}: {e}");
            e
        })
        .collect()
}

// ---- values -----------------------------------------------------------------------------

#[test]
fn reproducer_has_volume_64() {
    // √(5² − 3²) = 4, so the box is 4 × 4 × 4 = 64.
    let m = metrics("a = 5\nh = sqrt(a^2 - 3**2)\nresult = box(h, 4, 4)\n");
    assert!((m.volume - 64.0).abs() < 1e-9, "volume {}", m.volume);
}

#[test]
fn power_values() {
    assert_num("2 ** 10", 1024.0); // 2·2·…·2, ten times
    assert_num("9 ** 0.5", 3.0); // √9
    assert_num("2.5**2", 6.25);
    assert_num("0 ** 0", 1.0); // Python: 0 ** 0 = 1
    assert_num("(-2) ** 3", -8.0);
}

#[test]
fn power_binds_tighter_than_a_sign_on_its_left() {
    assert_num("-2 ** 2", -4.0); // −(2²)
    assert_num("(-2) ** 2", 4.0);
    assert_num("1 - 2 ** 2", -3.0); // 1 − 4
}

#[test]
fn power_takes_a_signed_exponent() {
    assert_num("2 ** -1", 0.5);
    assert_num("2 ** +3", 8.0);
    assert_num("2 ** -2 ** 2", 0.0625); // 2^(−(2²)) = 1/16
}

#[test]
fn power_groups_from_right_to_left() {
    // 2⁹, not 8² = 64.
    assert_num("2 ** 3 ** 2", 512.0);
    // Mixed spellings are one operator: 2⁹ again.
    assert_num("0 + 2 ** 3 ^ 2", 512.0);
    assert_num("0 + 2 ^ 3 ** 2", 512.0);
}

#[test]
fn power_binds_tighter_than_the_other_operators() {
    assert_num("2 * 3 ** 2", 18.0); // 2·9
    assert_num("3 ** 2 * 2", 18.0); // 9·2
    assert_num("36 / 3 ** 2", 4.0); // 36/9
    assert_num("1 + 3 ** 2", 10.0);
}

#[test]
fn power_of_items_calls_and_multiline_arguments() {
    assert_num_after("v = [3, 5]\n", "v[0] ** 2", 9.0);
    assert_num_after("v = [3, 5]\n", "2 ** v[0]", 8.0);
    assert_num("sqrt(16) ** 2", 16.0);
    assert_num("(\n2\n**\n3\n)", 8.0);
}

// ---- errors -----------------------------------------------------------------------------

#[test]
fn a_result_that_is_not_a_finite_real_number_is_an_error_at_the_operator() {
    for expr in ["(-8) ** 0.5", "0 ** -1", "10 ** 400"] {
        for e in errors_at_operator("a = 1\n", expr) {
            // The words of the `pow(x, y)` error.
            assert!(e.message.contains("no real finite value"), "{e}");
        }
    }
}

#[test]
fn an_operand_that_is_not_a_number_is_an_error_at_the_operator() {
    let setup = "b = box(2, 2, 2)\ns = \"abc\"\nv = [1, 2, 3]\nw = [[1, 2], [3, 4]]\n";
    for (expr, kind) in [
        ("b ** 2", "shape"),
        ("2 ** b", "shape"),
        ("s ** 2", "string"),
        ("2 ** s", "string"),
        ("v ** 2", "vector"),
        ("2 ** v", "vector"),
        ("w ** 2", "list"),
    ] {
        for e in errors_at_operator(setup, expr) {
            assert!(e.message.contains("takes numbers"), "{expr}: {e}");
            assert!(e.message.contains(kind), "{expr}: {e}");
        }
    }
}

#[test]
fn two_shapes_get_the_shape_operators() {
    let setup = "a = box(2, 2, 2)\nb = box(1, 1, 1)\n";
    for e in errors_at_operator(setup, "a ** b") {
        assert!(e.message.contains("takes numbers"), "{e}");
        assert!(e.hint.contains("`&`") && e.hint.contains("`-`"), "{e}");
    }
}

#[test]
fn a_missing_exponent_is_an_error_where_it_should_be() {
    for op in ["**", "^"] {
        let e = parse(&format!("a = 2 {op}\n")).unwrap_err();
        assert_eq!((e.line, e.col), (1, 7 + op.len()), "{e}");
        assert!(e.message.contains("expected a value"), "{e}");
        // A missing base: the operator as it is written.
        let e = parse(&format!("a = {op} 2\n")).unwrap_err();
        assert_eq!((e.line, e.col), (1, 5), "{e}");
        assert!(e.message.contains(&format!("found `{op}`")), "{e}");
    }
}

#[test]
fn a_long_power_chain_is_an_error_not_a_crash() {
    let src = format!("a = {}2\n", "2 ** ".repeat(20_000));
    let e = parse(&src).unwrap_err();
    assert!(e.message.contains("nested deeper"), "{e}");
}

#[test]
fn hints_that_list_the_operators_name_the_power_operator() {
    // An unknown character.
    let e = parse("a = 2 @ 3\n").unwrap_err();
    assert!(e.hint.contains("`**`"), "{e}");
    // Operands that do not combine.
    let e = match eval(&OcctKernel, "a = 2 + \"x\"\nresult = box(1, 1, 1)\n") {
        Ok(_) => panic!("expected an error"),
        Err(e) => e,
    };
    assert!(e.hint.contains("**"), "{e}");
}
