//! T217: `Session::eval_part` evaluates a program only up to the last assignment of a part.
//!
//! Provenance of expected values: analytic box volumes (product of the sizes). A statement
//! that reaches the kernel is seen by `Fault::SpherePanics`: `make_sphere` panics.

use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{PartEvalError, Session};

/// The observation, the volume of the output part and the number of left-out statements.
fn eval_part(src: &str, part: &str) -> Result<(String, f64, usize), PartEvalError> {
    let k = Faulty {
        inner: OcctKernel,
        fault: Fault::SpherePanics,
    };
    let mut s = Session::new(&k);
    let text = s.eval_part(src, Some(part))?;
    let model = s.model().unwrap();
    assert_eq!(model.result_name, part);
    Ok((text, k.volume(model.result()).unwrap(), model.left_out))
}

#[track_caller]
fn volume(src: &str, part: &str, want: f64, left_out: usize) {
    let (text, v, n) = eval_part(src, part).unwrap_or_else(|e| panic!("{e}"));
    assert!((v - want).abs() < 1e-6, "volume {v}, not {want}");
    assert_eq!(n, left_out, "left-out statements");
    assert!(text.starts_with(&format!("part `{part}`: valid")), "{text}");
}

#[test]
fn a_later_statement_does_not_reach_the_kernel() {
    volume(
        "a = box(2, 3, 4)\nb = sphere(5)\nresult = a + b\n",
        "a",
        24.0,
        2,
    );
}

#[test]
fn a_name_assigned_twice_gives_its_last_value() {
    volume(
        "a = box(2, 3, 4)\nb = box(1, 1, 1)\na = a.move(5, 0, 0) + box(5, 3, 4)\nc = sphere(1)\n",
        "a",
        84.0,
        1,
    );
}

#[test]
fn a_part_after_result_is_the_output() {
    volume(
        "result = box(1, 1, 1)\na = box(2, 3, 4)\nresult = sphere(1)\n",
        "a",
        24.0,
        1,
    );
}

/// The cut takes the `material` away, so it must not turn the earlier mass check into the
/// error "the model has no `material`". Without any `material` that error stays.
#[test]
fn a_mass_check_whose_material_is_left_out_is_left_out() {
    let src = "a = box(2, 3, 4)\nexpect(a, volume=24, mass=1)\nb = box(1, 1, 1)\n";
    let with = format!("{src}material(b, \"steel\")\n");
    let (text, _, n) = eval_part(&with, "b").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(n, 1);
    assert!(text.contains("expect ok: volume"), "{text}");
    assert!(!text.contains("mass"), "{text}");

    let e = eval_part(src, "b").unwrap_err();
    assert!(e.to_string().contains("line 2, col 1"), "{e}");
    assert!(e.to_string().contains("no `material`"), "{e}");
}

/// A failed `eval_part` leaves the session as it was.
#[test]
fn a_failure_keeps_the_model() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval_part("a = box(2, 3, 4)\n", None).unwrap();
    let e = s
        .eval_part("b = box(1, 1, 1)\nc = boxx(1)\n", Some("c"))
        .unwrap_err();
    assert_eq!(e.last_part.as_deref(), Some("b"));
    s.eval_part("b = box(1, 1, 1)\n", Some("x")).unwrap_err();
    assert_eq!(s.model().unwrap().result_name, "a");
}
