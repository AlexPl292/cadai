//! T137 acceptance checks: a boolean or a feature that returns a valid but wrong solid is an
//! error; a step with no effect (a cut that removes nothing, a union that adds nothing) is a
//! warning in the model and in the session observation.
//!
//! The silent kernel faults of the cited reports (ModelRift thread core, b123d #1332, #1597,
//! #1624) do not occur in cadai's OCCT build, so `cad_kernel::fault::Faulty` injects them:
//! one operation returns a wrong shape and reports success.
//!
//! Provenance of expected values: analytic.
//! - Box 10³ = 1000. A box 2³ at x 20..22 does not touch it; a box 2³ at 4..6 lies inside it.
//! - Box 20³ = 8000 and cylinder r 5, h 30 at (10, 10) from z 0: V(b) = 25π·30 = 750π,
//!   V(a ∩ b) = 25π·20 = 500π, so V(a ∪ b) = 8000 + 250π = 8785.398 (6 digits: 8785.4).
//!   A faulty union that returns `a` gives 8000.
//! - Error and warning positions: a binary operation at its operator, a call at its name
//!   (parser convention); columns counted with `awk '{print index($0, "...")}'`.

use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model, Session};

const CUT_OUTSIDE: &str = "a = box(10, 10, 10)\nb = box(2, 2, 2).move(20, 0, 0)\nresult = a - b";
const UNION_INSIDE: &str = "a = box(10, 10, 10)\nb = box(2, 2, 2).move(4, 4, 4)\nresult = a + b";
const BOX_CYL: &str = "a = box(20, 20, 20)\nb = cylinder(5, 30).move(10, 10, 0)\n";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn faulty(fault: Fault, src: &str) -> LangError {
    let k = Faulty {
        inner: OcctKernel,
        fault,
    };
    match eval(&k, src) {
        Ok(m) => panic!(
            "expected an error for {src:?} with {fault:?}, got volume {}",
            k.volume(m.result()).unwrap()
        ),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn assert_at(e: &LangError, line: usize, col: usize) {
    assert_eq!((e.line, e.col), (line, col), "wrong position: {e}");
}

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "{text:?} does not mention {w:?}"
        );
    }
}

fn volume(m: &Model<OcctShape>) -> f64 {
    OcctKernel.volume(m.result()).unwrap()
}

fn one_warning(m: &Model<OcctShape>) -> &LangError {
    assert_eq!(m.warnings.len(), 1, "warnings: {:?}", m.warnings);
    let w = &m.warnings[0];
    assert!(!w.hint.trim().is_empty(), "warning without a hint: {w}");
    w
}

// --- No effect: warnings on real geometry ---

#[test]
fn cut_outside_the_part_is_a_warning_naming_the_tool_and_its_place() {
    let m = ok(CUT_OUTSIDE);
    assert!((volume(&m) - 1000.0).abs() < 1e-6);
    let w = one_warning(&m);
    assert_at(w, 3, 12);
    assert_mentions(w, &["removed nothing", "`b`", "20"]);
}

#[test]
fn difference_call_outside_the_part_is_a_warning_at_the_call() {
    let src = "a = box(10, 10, 10)\nb = box(2, 2, 2).move(20, 0, 0)\nresult = difference(a, b)";
    let w = one_warning(&ok(src)).clone();
    assert_at(&w, 3, 10);
    assert_mentions(&w, &["removed nothing", "`b`"]);
}

#[test]
fn union_of_a_contained_solid_is_a_warning() {
    let m = ok(UNION_INSIDE);
    assert!((volume(&m) - 1000.0).abs() < 1e-6);
    let w = one_warning(&m);
    assert_at(w, 3, 12);
    assert_mentions(w, &["adds nothing", "`b`", "inside"]);
}

#[test]
fn session_observation_shows_the_warning() {
    let mut s = Session::new(&OcctKernel);
    let obs = s.eval(CUT_OUTSIDE).unwrap();
    assert!(obs.contains("warning: line 3, col 12"), "{obs}");
    let obs = s.eval(UNION_INSIDE).unwrap();
    assert!(obs.contains("warning: line 3, col 12"), "{obs}");
}

#[test]
fn ordinary_booleans_and_features_give_no_warning() {
    let srcs = [
        &format!("{BOX_CYL}result = a + b"),
        &format!("{BOX_CYL}result = a - b"),
        &format!("{BOX_CYL}result = a & b"),
        "p = box(20, 20, 10)\nresult = p.pad(circle(3, at=[10, 10], plane=p.face(\">Z\")), 5)",
        "p = box(20, 20, 10)\nresult = p.pocket(circle(3, at=[10, 10], plane=p.face(\">Z\")), 5)",
        "result = box(10, 10, 10).edges(\"|Z\").fillet(1)",
        "result = box(10, 10, 10).faces(\">Z\").shell(1)",
        "result = box(10, 10, 10).pattern_linear(X, 3, 10)",
    ];
    for src in srcs {
        let m = ok(src);
        assert!(m.warnings.is_empty(), "{src:?}: {:?}", m.warnings);
        let obs = Session::new(&OcctKernel).eval(src).unwrap();
        assert!(!obs.contains("warning"), "{src:?}: {obs}");
    }
}

#[test]
fn true_union_volume_is_the_formula() {
    let m = ok(&format!("{BOX_CYL}result = a + b"));
    let want = 8000.0 + 250.0 * std::f64::consts::PI;
    assert!((volume(&m) - want).abs() < 1e-6 * want, "{}", volume(&m));
}

// --- Silent kernel faults: errors ---

#[test]
fn union_that_drops_an_operand_is_an_error() {
    let e = faulty(Fault::UnionKeepsFirst, &format!("{BOX_CYL}result = a + b"));
    assert_at(&e, 3, 12);
    assert_mentions(&e, &["volume", "8000", "8785.4"]);
}

#[test]
fn pad_whose_union_drops_the_boss_is_an_error() {
    let src =
        "p = box(20, 20, 10)\nresult = p.pad(circle(3, at=[10, 10], plane=p.face(\">Z\")), 5)";
    let e = faulty(Fault::UnionKeepsFirst, src);
    assert_at(&e, 2, 12);
    assert_mentions(&e, &["volume"]);
}

#[test]
fn cut_that_ignores_an_overlapping_tool_is_an_error() {
    let e = faulty(
        Fault::DifferenceKeepsFirst,
        &format!("{BOX_CYL}result = a - b"),
    );
    assert_at(&e, 3, 12);
    assert_mentions(&e, &["removed nothing", "overlap"]);
}

#[test]
fn pocket_that_ignores_its_overlapping_tool_does_not_blame_the_tool_position() {
    let src =
        "p = box(20, 20, 10)\nresult = p.pocket(circle(3, at=[10, 10], plane=p.face(\">Z\")), 5)";
    let e = faulty(Fault::DifferenceKeepsFirst, src);
    assert_at(&e, 2, 12);
    assert!(
        !e.to_string().contains("does not overlap"),
        "the tool overlaps the part: {e}"
    );
    assert_mentions(&e, &["overlap"]);
}

#[test]
fn cut_that_adds_material_is_an_error() {
    let e = faulty(Fault::DifferenceAdds, &format!("{BOX_CYL}result = a - b"));
    assert_at(&e, 3, 12);
    assert_mentions(&e, &["volume"]);
}

#[test]
fn intersection_larger_than_an_operand_is_an_error() {
    let e = faulty(
        Fault::IntersectionKeepsFirst,
        &format!("{BOX_CYL}result = a & b"),
    );
    assert_at(&e, 3, 12);
    assert_mentions(&e, &["volume"]);
}

#[test]
fn finishing_features_that_return_their_input_are_errors() {
    let cases = [
        (
            Fault::FilletKeepsInput,
            "result = box(10, 10, 10).edges(\"|Z\").fillet(1)",
            "fillet",
        ),
        (
            Fault::ChamferKeepsInput,
            "result = box(10, 10, 10).edges(\"|Z\").chamfer(1)",
            "chamfer",
        ),
        (
            Fault::ShellKeepsInput,
            "result = box(10, 10, 10).faces(\">Z\").shell(1)",
            "shell",
        ),
        (
            Fault::DraftKeepsInput,
            "result = box(10, 10, 10).faces(\"#Z\").draft(5, XY)",
            "draft",
        ),
    ];
    for (fault, src, name) in cases {
        let e = faulty(fault, src);
        assert_at(&e, 1, 38);
        assert_mentions(&e, &[name, "unchanged"]);
    }
}

#[test]
fn offset2d_that_returns_its_input_is_an_error() {
    let e = faulty(
        Fault::OffsetProfileKeepsInput,
        "p = offset2d(rect(10, 10), 2)\nresult = extrude(p, 5)",
    );
    assert_at(&e, 1, 5);
    assert_mentions(&e, &["offset2d", "unchanged"]);
}

#[test]
fn a_shape_without_volume_is_an_error() {
    let e = faulty(
        Fault::ExtrudeKeepsProfile,
        "result = extrude(rect(10, 10), 5)",
    );
    assert_at(&e, 1, 10);
    assert_mentions(&e, &["empty"]);
}

// --- Review checks ---
// - A box 10³ drafted 5° at its +X face about the plane z = 5 (the face's middle) keeps its
//   volume (the section area is linear in z and odd about z = 5) and its 6 faces; the
//   tilted face's area is 100 / cos 5° ≠ 100, so the part did change.
// - group of a box 100³ (10⁶) and a box 2³ (8) at x 200: a faulty union that keeps the big
//   box loses 8, far above the volume noise of two boxes.
// - A box 2³ at z 8.001..10.001 on a box 10³ sticks out by 2·2·0.001 = 0.004 (0.05 % of
//   its own volume): the part changes, so no "adds nothing" warning.

#[test]
fn draft_about_the_middle_of_a_face_is_not_called_unchanged() {
    let m = ok("result = box(10, 10, 10).faces(\">X\").draft(5, XY.offset(5))");
    assert!((volume(&m) - 1000.0).abs() < 1e-3, "{}", volume(&m));
}

#[test]
fn group_union_that_drops_a_small_member_is_an_error() {
    let e = faulty(
        Fault::UnionKeepsFirst,
        "result = group([box(100, 100, 100), box(2, 2, 2).move(200, 0, 0)])",
    );
    // The list item `box(2, 2, 2).move(...)` is a method call: placed at `move`.
    assert_at(&e, 1, 50);
    assert_mentions(&e, &["volume"]);
}

#[test]
fn union_that_sticks_out_a_little_gives_no_warning() {
    let m = ok("a = box(10, 10, 10)\nb = box(2, 2, 2).move(4, 4, 8.001)\nresult = a + b");
    assert!((volume(&m) - 1000.004).abs() < 1e-6, "{}", volume(&m));
    assert!(m.warnings.is_empty(), "{:?}", m.warnings);
}
