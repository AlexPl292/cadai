//! T054 acceptance checks (language part): `draft` tilts selected faces about a neutral plane.
//!
//! Provenance of expected values: analytic, t = tan 5°.
//! - Box 40 × 30 × 20, side faces drafted +5° about XY (pull direction +Z): the section at
//!   height z is (40 − 2zt)(30 − 2zt), quadratic in z, so the prismatoid formula
//!   V = h/6·(A(0) + 4A(h/2) + A(h)) is exact. A −5° draft gives (40 + 2zt)(30 + 2zt).
//! - Cylinder r 10, h 20, side drafted +5° about XY: a cone frustum with r1 = 10 and
//!   r2 = 10 − 20t, V = πh/3·(r1² + r1·r2 + r2²).
//! - Sign rule (OCCT `BRepOffsetAPI_DraftAngle::Add`): a positive angle removes matter on the
//!   side of the neutral plane its normal points to. The bottom face as neutral plane has the
//!   outward normal −Z, so +5° there grows the part going up, like −5° about XY.
//!   The oracle (build123d `draft`, evals/parts/drafted_*) confirms the +5° values.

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
    OcctKernel.metrics(ok(src).result()).unwrap()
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

fn assert_mentions_all(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "error {text:?} does not mention {w:?}"
        );
    }
}

fn t() -> f64 {
    5f64.to_radians().tan()
}

/// Box 40 × 30 × 20 with its sides drafted `sign`·5° about XY.
fn drafted_box_volume(sign: f64) -> f64 {
    let t = sign * t();
    let a = |z: f64| (40.0 - 2.0 * z * t) * (30.0 - 2.0 * z * t);
    20.0 / 6.0 * (a(0.0) + 4.0 * a(10.0) + a(20.0))
}

const BLANK: &str = "blank = box(40, 30, 20)\n";

#[test]
fn draft_side_faces_about_the_bottom_plane() {
    for line in [
        "result = blank.faces(\"#Z\").draft(5, XY)",
        "result = draft(blank, blank.faces(\"#Z\"), 5, XY)",
        "result = blank.draft(blank.faces(\"#Z\"), 5, XY)",
        "result = draft(blank.faces(\"#Z\"), 5, XY)",
        "result = blank.draft(faces=blank.faces(\"#Z\"), angle=5, neutral_plane=XY)",
        "result = taper(blank, blank.faces(\"#Z\"), 5, XY)",
    ] {
        let m = metrics(&format!("{BLANK}{line}\n"));
        assert!(m.valid, "{line}");
        assert_eq!(m.solids, 1, "{line}");
        assert_close(m.volume, drafted_box_volume(1.0));
        // The bottom stays 40 × 30; the top shrinks, so the bbox is the original box.
        for i in 0..3 {
            assert!((m.bbox.min[i] - 0.0).abs() < 1e-5, "{line}: {:?}", m.bbox);
        }
        assert!((m.bbox.max[0] - 40.0).abs() < 1e-5, "{line}: {:?}", m.bbox);
        assert!((m.bbox.max[1] - 30.0).abs() < 1e-5, "{line}: {:?}", m.bbox);
        assert!((m.bbox.max[2] - 20.0).abs() < 1e-5, "{line}: {:?}", m.bbox);
    }
}

#[test]
fn negative_angle_grows_the_part_away_from_the_neutral_plane() {
    let m = metrics(&format!(
        "{BLANK}result = blank.faces(\"#Z\").draft(-5, XY)\n"
    ));
    assert_close(m.volume, drafted_box_volume(-1.0));
    // The top grows by 20t on each side: width 40 + 40t.
    let grow = 40.0 * t();
    assert!(
        (m.bbox.max[0] - m.bbox.min[0] - (40.0 + grow)).abs() < 1e-5,
        "{:?}",
        m.bbox
    );
}

#[test]
fn face_plane_as_neutral_plane_uses_the_outward_normal() {
    let m = metrics(&format!(
        "{BLANK}result = blank.faces(\"#Z\").draft(5, blank.face(\"<Z\"))\n"
    ));
    assert_close(m.volume, drafted_box_volume(-1.0));
}

#[test]
fn neutral_plane_offset_moves_the_hinge() {
    // Hinge at the top (z = 20), −5°: matter is added above the hinge and removed below it.
    // Section at z: (40 + 2(z − 20)t)(30 + 2(z − 20)t), the +5° box sections in reverse order,
    // so the volume is the same.
    let m = metrics(&format!(
        "{BLANK}result = blank.faces(\"#Z\").draft(-5, XY.offset(20))\n"
    ));
    assert_close(m.volume, drafted_box_volume(1.0));
    assert!((m.bbox.max[2] - 20.0).abs() < 1e-5 && m.bbox.min[2].abs() < 1e-5);
}

#[test]
fn cylinder_side_becomes_a_cone() {
    let m = metrics("c = cylinder(10, 20)\nresult = c.faces(type=\"cylinder\").draft(5, XY)\n");
    let (r1, r2, h) = (10.0, 10.0 - 20.0 * t(), 20.0);
    assert_close(m.volume, PI * h / 3.0 * (r1 * r1 + r1 * r2 + r2 * r2));
    assert!(m.valid);
}

#[test]
fn drafted_faces_carry_the_statement_name() {
    let m = ok(&format!(
        "{BLANK}d = blank.faces(\"#Z\").draft(5, XY)\nwalls = d.faces(created_by=d)\n"
    ));
    let walls = m.selection("walls").expect("selection `walls`");
    assert_eq!(walls.items.len(), 4);
}

#[test]
fn bad_angles_are_errors_at_the_angle() {
    for angle in ["0", "90", "-90", "95", "-120"] {
        let line = format!("result = blank.faces(\"#Z\").draft({angle}, XY)");
        let e = err(&format!("{BLANK}{line}\n"));
        let col = line.find(&format!("({angle},")).unwrap() + 2;
        assert_eq!((e.line, e.col), (2, col), "{angle}: {e}");
        assert_mentions_all(&e, &["draft", "angle"]);
    }
}

#[test]
fn face_that_cannot_be_drafted_is_named() {
    let e = err("ball = sphere(10)\nresult = ball.faces().draft(5, XY)\n");
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["draft", "sphere"]);
}

#[test]
fn face_parallel_to_the_neutral_plane_is_an_error() {
    let e = err(&format!(
        "{BLANK}result = blank.faces(\">Z\").draft(5, XY)\n"
    ));
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["draft", "parallel"]);
}

#[test]
fn draft_rejects_edges_and_faces_of_another_shape() {
    let e = err(&format!(
        "{BLANK}result = blank.draft(blank.edges(\"|Z\"), 5, XY)\n"
    ));
    assert_mentions_all(&e, &["faces"]);
    let e = err(&format!(
        "{BLANK}other = box(40, 30, 20)\nresult = blank.draft(other.faces(\"#Z\"), 5, XY)\n"
    ));
    assert_mentions_all(&e, &["another shape"]);
}

#[test]
fn draft_needs_a_neutral_plane() {
    let e = err(&format!("{BLANK}result = blank.faces(\"#Z\").draft(5)\n"));
    assert_mentions_all(&e, &["neutral_plane"]);
}

#[test]
fn spec_and_skill_document_draft() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    assert!(
        spec.contains("draft(part, faces, angle, neutral_plane)"),
        "grammar/cad.ebnf does not document draft"
    );
    let skill = include_str!("../../../skills/cadai-modeling/SKILL.md");
    assert!(
        skill.contains("draft("),
        "the modeling skill does not mention draft"
    );
}

/// The face that fails is named in the failure sentence itself, not only in the list of the
/// whole selection. Box 40 × 30 × 20: bottom centre (20, 15, 0), top centre (20, 15, 20).
#[test]
fn review_failing_face_is_named_by_its_centre() {
    let e = err(&format!("{BLANK}result = blank.faces().draft(5, XY)\n"));
    let text = e.to_string();
    let at = text.find("parallel").expect("mentions parallel");
    let sentence_start = text[..at].rfind(':').unwrap_or(0);
    let sentence = &text[sentence_start..at + 200.min(text.len() - at)];
    assert!(
        sentence.contains("(20, 15, 0)") || sentence.contains("(20, 15, 20)"),
        "the failure sentence does not name the face: {text}"
    );
}
