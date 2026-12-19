//! T139 acceptance checks: a solid boolean that fails, or whose result fails the result
//! checks (T137 volumes, T021/T022 one connected solid), is run again with a ladder of
//! retries: fuzzy 1e-7, 1e-6, 1e-5, 1e-4 of the model size, glue mode, split seams. The
//! first retry whose result passes every check wins, and a warning names it. If no retry
//! passes, the error of the plain run stays.
//!
//! Real reproducers (cadai's OCCT 7.9.3 gives 2 separate solids without the ladder):
//! two boxes 10³ meant to share a face, with a gap of 1e-6 or 1e-5, or with one turned by
//! 1e-5° about Z (a wedge gap up to 10·sin(1e-5°) = 1.75e-6). The cited issues (CQ #1183,
//! #949, #2020) give correct results or correct errors in cadai; no real case of glue or
//! seam repair was found, so those steps use injected faults (`Faulty`, as in T137).
//!
//! Provenance of expected values: analytic.
//! - Two boxes 10³: 2000. A closed gap adds at most 10·10·1e-5 = 1e-3; the oracle
//!   (build123d `fuse(tol=1e-5)`) gives 2000.000021 (gap 1e-6) and 2000.000213 (gap 1e-5).
//! - Model size: the diagonal of the operands' common bbox. Gap 1e-6 at offset (2, 2):
//!   bbox 20.000001 × 12 × 12, diagonal √688 = 26.23; fuzzy 1e-7 · 26.23 = 2.6e-6 closes
//!   the gap, so the first step wins. Gap 1e-5: 2.6e-6 does not, 1e-6 · 26.23 = 2.6e-5
//!   does: the second step wins.
//! - Box 20³ = 8000, cylinder r 5, h 30 at (10, 10): V(a ∪ b) = 8000 + 250π,
//!   V(a − b) = 8000 − 500π, V(a ∩ b) = 500π. Pocket r 3, depth 5 in box 20·20·10:
//!   4000 − 45π. Three boxes 10³ in a row: 3000. Group of two boxes 2³: 16.
//! - Positions: a binary operation at its operator, a call at its name (parser
//!   convention); columns counted with `awk '{print index($0, "+")}'`.

use std::f64::consts::PI;

use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model, Session};

const GAP_1E6: &str = "result = box(10, 10, 10) + box(10, 10, 10).move(10.000001, 2, 2)";
const GAP_1E5: &str = "result = box(10, 10, 10) + box(10, 10, 10).move(10.00001, 2, 2)";
const TURNED: &str =
    "result = box(10, 10, 10) + box(10, 10, 10).rotate(0.00001, axis=Z).move(0, 10, 0)";
const TOUCHING: &str = "result = box(10, 10, 10) + box(10, 10, 10).move(10, 2, 2)";
const BOX_CYL: &str = "a = box(20, 20, 20)\nb = cylinder(5, 30).move(10, 10, 0)\n";

fn ok_with<K: Kernel>(k: &K, src: &str) -> Model<K::Shape> {
    match eval(k, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn faulty(fault: Fault) -> Faulty<OcctKernel> {
    Faulty {
        inner: OcctKernel,
        fault,
    }
}

fn solids(s: &OcctShape) -> usize {
    OcctKernel.metrics(s).unwrap().solids
}

fn assert_volume(s: &OcctShape, expected: f64, tol: f64) {
    let v = OcctKernel.volume(s).unwrap();
    assert!(
        (v - expected).abs() <= tol,
        "volume {v}, expected {expected} ± {tol}"
    );
}

/// The one warning of `m`: a retry, at `line`/`col`, naming every word of `words`.
fn retry_warning<S>(m: &Model<S>, line: usize, col: usize, words: &[&str]) -> LangError {
    assert_eq!(m.warnings.len(), 1, "warnings: {:?}", m.warnings);
    let w = m.warnings[0].clone();
    assert_eq!((w.line, w.col), (line, col), "wrong position: {w}");
    assert!(!w.hint.trim().is_empty(), "warning without a hint: {w}");
    let text = w.to_string().to_lowercase();
    for word in words {
        assert!(
            text.contains(&word.to_lowercase()),
            "{text:?} does not mention {word:?}"
        );
    }
    w
}

// --- Real reproducers: a gap of 1e-6..1e-5 between faces meant to touch ---

#[test]
fn union_across_a_gap_of_1e6_joins_with_the_smallest_fuzzy_step() {
    let m = ok_with(&OcctKernel, GAP_1E6);
    assert_eq!(solids(m.result()), 1);
    assert_volume(m.result(), 2000.0, 1e-3);
    retry_warning(&m, 1, 26, &["fuzzy", "1e-7 of the model size"]);
}

#[test]
fn union_across_a_gap_of_1e5_joins_at_the_second_fuzzy_step() {
    let m = ok_with(&OcctKernel, GAP_1E5);
    assert_eq!(solids(m.result()), 1);
    assert_volume(m.result(), 2000.0, 1e-3);
    retry_warning(&m, 1, 26, &["fuzzy", "1e-6 of the model size"]);
}

#[test]
fn union_with_a_box_turned_by_1e5_degrees_joins() {
    let m = ok_with(&OcctKernel, TURNED);
    assert_eq!(solids(m.result()), 1);
    assert_volume(m.result(), 2000.0, 1e-3);
    retry_warning(&m, 1, 26, &["fuzzy"]);
}

#[test]
fn session_observation_shows_the_retry() {
    let obs = Session::new(&OcctKernel).eval(GAP_1E6).unwrap();
    assert!(obs.contains("warning: line 1, col 26"), "{obs}");
    assert!(obs.to_lowercase().contains("fuzzy"), "{obs}");
}

// --- The ladder does not hide real mistakes and costs nothing on success ---

#[test]
fn a_real_gap_keeps_the_plain_error() {
    let src = "result = box(10, 10, 10) + box(10, 10, 10).move(15, 0, 0)";
    let e = match eval(&OcctKernel, src) {
        Ok(_) => panic!("a 5 mm gap must stay an error"),
        Err(e) => e,
    };
    assert_eq!((e.line, e.col), (1, 26), "{e}");
    assert!(e.message.contains("gives 2 separate solids"), "{e}");
    assert!(!e.message.to_lowercase().contains("fuzzy"), "{e}");
}

#[test]
fn booleans_that_pass_plain_give_no_retry_warning() {
    let srcs = [
        TOUCHING,
        &format!("{BOX_CYL}result = a + b"),
        &format!("{BOX_CYL}result = a - b"),
        &format!("{BOX_CYL}result = a & b"),
        "result = box(10, 10, 10).pattern_linear(X, 3, 10)",
    ];
    for src in srcs {
        let m = ok_with(&OcctKernel, src);
        assert!(m.warnings.is_empty(), "{src:?}: {:?}", m.warnings);
    }
}

// --- Injected faults: each step of the ladder, each kind of boolean ---

#[test]
fn union_that_drops_an_operand_only_in_the_plain_run_is_retried() {
    let src = format!("{BOX_CYL}result = a + b");
    let m = ok_with(&faulty(Fault::PlainUnionKeepsFirst), &src);
    assert_volume(m.result(), 8000.0 + 250.0 * PI, 1e-2);
    retry_warning(&m, 3, 12, &["fuzzy", "1e-7 of the model size"]);
}

#[test]
fn difference_that_fails_only_in_the_plain_run_is_retried() {
    let src = format!("{BOX_CYL}result = a - b");
    let m = ok_with(&faulty(Fault::PlainDifferenceFails), &src);
    assert_volume(m.result(), 8000.0 - 500.0 * PI, 1e-2);
    retry_warning(&m, 3, 12, &["fuzzy"]);
}

#[test]
fn difference_call_is_retried_at_the_call() {
    let src = format!("{BOX_CYL}result = difference(a, b)");
    let m = ok_with(&faulty(Fault::PlainDifferenceFails), &src);
    assert_volume(m.result(), 8000.0 - 500.0 * PI, 1e-2);
    retry_warning(&m, 3, 10, &["fuzzy"]);
}

#[test]
fn intersection_larger_than_an_operand_only_in_the_plain_run_is_retried() {
    let src = format!("{BOX_CYL}result = a & b");
    let m = ok_with(&faulty(Fault::PlainIntersectionKeepsFirst), &src);
    assert_volume(m.result(), 500.0 * PI, 1e-2);
    retry_warning(&m, 3, 12, &["fuzzy"]);
}

#[test]
fn pocket_whose_plain_cut_fails_is_retried() {
    let src =
        "p = box(20, 20, 10)\nresult = p.pocket(circle(3, at=[10, 10], plane=p.face(\">Z\")), 5)";
    let m = ok_with(&faulty(Fault::PlainDifferenceFails), src);
    assert_volume(m.result(), 4000.0 - 45.0 * PI, 1e-2);
    retry_warning(&m, 2, 12, &["fuzzy"]);
}

#[test]
fn pattern_and_group_unions_are_retried() {
    let k = faulty(Fault::PlainUnionKeepsFirst);
    let m = ok_with(&k, "result = box(10, 10, 10).pattern_linear(X, 3, 10)");
    assert_volume(m.result(), 3000.0, 1e-3);
    assert!(!m.warnings.is_empty(), "no retry warning");
    let m = ok_with(
        &k,
        "result = group([box(2, 2, 2), box(2, 2, 2).move(5, 0, 0)])",
    );
    assert_volume(m.result(), 16.0, 1e-6);
    assert!(!m.warnings.is_empty(), "no retry warning");
}

#[test]
fn glue_step_runs_when_every_fuzzy_step_fails() {
    let m = ok_with(&faulty(Fault::BooleansFailUnlessGlue), TOUCHING);
    assert_eq!(solids(m.result()), 1);
    assert_volume(m.result(), 2000.0, 1e-6);
    retry_warning(&m, 1, 26, &["glue"]);
}

#[test]
fn seam_step_runs_when_fuzzy_and_glue_fail() {
    let src = format!("{BOX_CYL}result = a + b");
    let m = ok_with(&faulty(Fault::BooleansFailUnlessSplitSeams), &src);
    assert_volume(m.result(), 8000.0 + 250.0 * PI, 1e-2);
    retry_warning(&m, 3, 12, &["seam"]);
}

#[test]
fn a_fault_in_every_run_keeps_the_plain_error() {
    let src = format!("{BOX_CYL}result = a + b");
    let e = match eval(&faulty(Fault::UnionKeepsFirst), &src) {
        Ok(_) => panic!("a union that drops an operand in every run must stay an error"),
        Err(e) => e,
    };
    assert_eq!((e.line, e.col), (3, 12), "{e}");
    assert!(e.message.contains("wrong solid"), "{e}");
}
