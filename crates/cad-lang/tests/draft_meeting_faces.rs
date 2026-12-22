//! T230 acceptance checks: a `draft` that fails because the drafted faces meet inside the
//! part names the largest angle that works and the distance from the neutral plane where the
//! faces meet.
//!
//! Provenance (analytic). A plane drafted by θ about a neutral plane normal to the pull moves
//! by d·tan θ along its normal at the distance d from that plane.
//! - Reproducer A: the side planes of the trapezoid (half angle 15°) meet at y = −136.66 in the
//!   section; they reach the bottom of the R50 arc (y = −75) when d·tan θ / sin 15° = 61.66.
//!   At θ = 15°: d = 61.66·cos 15° = 59.56. At d = 60: θ = atan(61.66·sin 15° / 60) = 14.89°.
//!   The task accepts an angle in [14.0, 14.92].
//! - Reproducer B: each side plane is 6.64 from the arc centre and moves out by d·tan 7°; the
//!   R14.5 arc shrinks by d·tan 7°. They stop meeting at d = (14.5 − 6.64) / (2·tan 7°) = 32.0.
//!   At d = 60: θ = atan(7.86 / 120) = 3.75°.
//! - The way out of A (height 55): build123d `draft` measured by `oracle/measure.py`
//!   (`tests/oracle/draft_meeting_faces.py`): volume 155787.46855864994.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, with_note_search_probes, LangError};

const A: &str = "ang = 15
w2 = 62.5 - 25 / cos(ang)
trap2 = polygon([[-w2, 0], [w2, 0], [w2 - 110 * tan(ang), -110], [-w2 + 110 * tan(ang), -110]])
i1 = extrude(trap2 & circle(50, at=[0, -25]), HEIGHT)
result = (i1.faces(\"#Z\") - i1.face(\">Y\")).draft(15, XY)
";

const B: &str = "plan = hull([circle(14.5, at=[-100, 0]), rect(1, 70, at=[41.5, 0])])
pprof = offset2d(plan, -(7 + 7 * tan(7))) - circle(14.5, at=[-100, 0])
tool = extrude(pprof, 60)
result = (tool.faces() - tool.faces(\">Z\") - tool.faces(\"<Z\")).draft(-7, XY)
";

const ANGLE_KEY: &str = "the largest angle that works for these faces: about ";
const MEET_KEY: &str = "close a face between them, ";

fn a(height: f64) -> String {
    A.replace("HEIGHT", &height.to_string())
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// The number that follows `key` in `text` (sign dropped).
fn number_after(text: &str, key: &str) -> f64 {
    let at = text
        .find(key)
        .unwrap_or_else(|| panic!("{key:?} is not in {text:?}"))
        + key.len();
    let num: String = text[at..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    num.trim_end_matches('.')
        .parse::<f64>()
        .unwrap_or_else(|_| panic!("no number after {key:?} in {text:?}"))
        .abs()
}

fn within(got: f64, want: f64, rel: f64, what: &str, text: &str) {
    assert!(
        (got - want).abs() <= rel * want,
        "{what}: got {got}, expected {want} within {}%: {text}",
        rel * 100.0
    );
}

fn assert_no_size_advice(e: &LangError) {
    let text = e.to_string().to_lowercase();
    assert!(!text.contains("too small"), "size advice: {text}");
    assert!(!text.contains("very large"), "size advice: {text}");
}

fn assert_way_out(e: &LangError) {
    let hint = e.hint.to_lowercase();
    for w in ["angle of at most", "tall", "cut or intersect"] {
        assert!(hint.contains(w), "the hint does not say {w:?}: {}", e.hint);
    }
}

#[test]
fn meeting_faces_name_the_largest_angle_and_the_meeting_height() {
    let e = err(&a(60.0));
    let text = e.message.clone();
    let angle = number_after(&text, ANGLE_KEY);
    assert!(
        (14.0..=14.92).contains(&angle),
        "largest angle {angle} not in [14.0, 14.92]: {text}"
    );
    within(
        number_after(&text, MEET_KEY),
        59.56,
        0.03,
        "meeting height",
        &text,
    );
    assert!(
        text.contains("they reach 60 from it"),
        "the far end 60 is not named: {text}"
    );
    assert_no_size_advice(&e);
    assert_way_out(&e);
}

#[test]
fn concave_end_pocket_tool_names_the_same_limits() {
    let e = err(B);
    let text = e.message.clone();
    within(
        number_after(&text, ANGLE_KEY),
        3.75,
        0.03,
        "largest angle",
        &text,
    );
    within(
        number_after(&text, MEET_KEY),
        32.0,
        0.03,
        "meeting height",
        &text,
    );
    assert!(
        text.contains("they reach 60 from it"),
        "the far end 60 is not named: {text}"
    );
    assert_no_size_advice(&e);
    assert_way_out(&e);
}

#[test]
fn the_way_out_of_the_hint_works() {
    let m = match eval(&OcctKernel, &a(55.0)) {
        Ok(m) => m,
        Err(e) => panic!("the 55 tall body does not draft: {e}"),
    };
    let got = OcctKernel.metrics(m.result()).unwrap();
    assert_eq!(got.solids, 1);
    let want = 155787.46855864994;
    assert!(
        (got.volume - want).abs() <= 1e-6 * want,
        "volume {} expected {want}",
        got.volume
    );
}

#[test]
fn a_draft_that_fails_at_every_angle_gets_no_limit_sentence() {
    let e = err("ball = sphere(10)\nresult = ball.faces().draft(5, XY)\n");
    let text = e.to_string().to_lowercase();
    assert!(!text.contains("largest angle"), "{text}");
    assert!(!text.contains("between them"), "{text}");
    assert!(text.contains("sphere"), "{text}");
}

/// The search stops at its probe limit (the test form of its time budget) and still names an
/// angle that works, marked as a lower bound.
#[test]
fn a_search_stopped_at_its_limit_names_a_lower_bound() {
    let e = with_note_search_probes(1, || err(&a(60.0)));
    let text = e.message.clone();
    let angle = number_after(&text, ANGLE_KEY);
    assert!(angle > 0.0 && angle < 14.92, "{text}");
    assert!(
        text.contains("or more"),
        "not marked as a lower bound: {text}"
    );
}

#[test]
fn a_draft_that_works_builds_once() {
    let before = cad_kernel::testing::draft_builds();
    eval(
        &OcctKernel,
        "blank = box(40, 30, 20)\nresult = blank.faces(\"#Z\").draft(5, XY)\n",
    )
    .unwrap();
    assert_eq!(cad_kernel::testing::draft_builds() - before, 1);
}

/// Review check: reproducer A from z = −78 to 60. The side planes meet only above XY, still
/// at 59.56 (analytic, above); below XY they tilt apart. The height that the hint gives for
/// the side that reaches 60 must not be above 59.56, or its way out fails again.
#[test]
fn review_faces_on_both_sides_name_the_height_of_each_side() {
    let src = A
        .replace("HEIGHT", "138")
        .replace(", 138)\n", ", 138).move(0, 0, -78)\n");
    let e = err(&src);
    let hint = e.hint.clone();
    let top = number_after(&hint, "only ");
    assert!(top <= 59.56, "the height above XY is {top}: {hint}");
    within(top, 59.56, 0.03, "height above XY", &hint);
    assert!(hint.contains("cut or intersect"), "{hint}");
}

/// Review check: a draft of two or more faces that fails at every angle (the top and bottom
/// faces are parallel to the neutral plane) keeps the kernel's message.
#[test]
fn review_several_faces_that_fail_at_every_angle_get_no_limit_sentence() {
    let e = err("blank = box(40, 30, 20)\nresult = blank.faces().draft(5, XY)\n");
    let text = e.to_string().to_lowercase();
    assert!(!text.contains("largest angle"), "{text}");
    assert!(text.contains("parallel"), "{text}");
}
