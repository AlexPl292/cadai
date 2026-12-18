//! T112 acceptance checks: `draft(..., pull=<vector>)` tilts faces toward a pull direction
//! about a neutral plane that need not be perpendicular to it.
//!
//! Provenance of expected values:
//! - Inclined box: box x −20..20, y −60..0, z 0..60; its 4 side faces drafted 15° with pull
//!   +Z about the plane through (0, 0, 20) with normal (0, sin 20°, cos 20°). Each drafted
//!   face is the plane through its hinge line (face ∩ neutral plane) whose angle with +Z is
//!   15°, leaning in above the hinge. The y faces keep a horizontal hinge: normals
//!   (0, ±cos 15°, sin 15°) through z = 20 (y = 0) and z = 20 + 60·tan 20° (y = −60). The x
//!   faces have the hinge direction (0, 1, −tan 20°); their normal is
//!   cos φ·(±1, 0, 0) + sin φ·(0, tan 20°, 1)·cos 20° with sin φ = sin 15° / cos 20°. Every
//!   section z = const is a quadrilateral with vertices linear in z, so the area is quadratic
//!   and the prismatoid formula V = h/6·(A(0) + 4A(30) + A(60)) is exact: 154253.7462446984
//!   (section clipping in Python, midpoint rule with 6000 steps 154253.7461004).
//!   Oracle: OCP 8.0.1 `BRepOffsetAPI_DraftAngle::Add(face, +Z, 15°, plane)` on the same box,
//!   `BRepGProp` volume 154253.74624469888, valid.
//! - Way-out cylinder: r 10, h 30, drafted 15° with pull +Z about z = 20: radius
//!   r(z) = 10 − (z − 20)·tan 15°, V = π∫₀³⁰ r² dz, exact by Simpson (r² is quadratic).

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

fn assert_mentions_all(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "error {text:?} does not mention {w:?}"
        );
    }
}

const INCLINED: &str = "plane(origin=[0, 0, 20], normal=[0, sin(20), cos(20)])";

#[test]
fn draft_with_vertical_pull_about_an_inclined_plane() {
    let m = metrics(&format!(
        "blank = box(40, 60, 60).move(-20, -60, 0)\n\
         result = blank.faces(\"#Z\").draft(15, {INCLINED}, pull=Z)\n"
    ));
    assert_eq!(m.solids, 1);
    let want = 154253.7462446984;
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume {}, expected {want}",
        m.volume
    );
}

#[test]
fn pull_along_the_plane_normal_gives_todays_draft() {
    let blank = "blank = box(40, 30, 20)\n";
    for plane in ["XY.offset(5)", "XY", "blank.face(\"<Z\")"] {
        let pull = if plane.contains("<Z") { "-Z" } else { "Z" };
        let old = metrics(&format!(
            "{blank}result = blank.faces(\"#Z\").draft(5, {plane})\n"
        ));
        let new = metrics(&format!(
            "{blank}result = blank.faces(\"#Z\").draft(5, {plane}, pull={pull})\n"
        ));
        assert_eq!(new.solids, 1);
        assert!(
            (new.volume - old.volume).abs() <= 1e-9 * old.volume,
            "{plane}: volume with pull {}, without {}",
            new.volume,
            old.volume
        );
    }
}

/// The `plane(origin=..., normal=...)` call in `text`, brackets balanced.
fn plane_call(text: &str) -> &str {
    let start = text
        .find("plane(origin=")
        .unwrap_or_else(|| panic!("no `plane(origin=` way out in {text:?}"));
    let mut depth = 0;
    for (i, ch) in text[start..].char_indices() {
        match ch {
            '(' | '[' => depth += 1,
            ')' | ']' => {
                depth -= 1;
                if depth == 0 {
                    return &text[start..=start + i];
                }
            }
            _ => {}
        }
    }
    panic!("unbalanced plane call in {text:?}")
}

#[test]
fn round_wall_about_an_inclined_plane_names_the_face_and_gives_a_way_out() {
    for (solid, kind, ty) in [
        ("cylinder(10, 30)", "cylindrical", "cylinder"),
        ("cone(10, 6, 30)", "conical", "cone"),
    ] {
        let e = err(&format!(
            "c = {solid}\nresult = c.faces(type=\"{ty}\").draft(15, {INCLINED}, pull=Z)\n"
        ));
        assert_mentions_all(&e, &[kind, "face at (", "circle", "pull"]);
    }
    // The way out the cylinder message gives builds the expected frustum.
    let e = err(&format!(
        "c = cylinder(10, 30)\nresult = c.faces(type=\"cylinder\").draft(15, {INCLINED}, pull=Z)\n"
    ));
    let text = format!("{} {}", e.message, e.hint);
    let plane = plane_call(&text);
    let m = metrics(&format!(
        "c = cylinder(10, 30)\nresult = c.faces(type=\"cylinder\").draft(15, {plane}, pull=Z)\n"
    ));
    let t = 15f64.to_radians().tan();
    let r2 = |z: f64| (10.0 - (z - 20.0) * t).powi(2);
    let want = PI * 30.0 / 6.0 * (r2(0.0) + 4.0 * r2(15.0) + r2(30.0));
    assert_eq!(m.solids, 1);
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "way out {plane}: volume {}, expected {want}",
        m.volume
    );
}

#[test]
fn round_wall_with_pull_off_its_axis_names_the_axis() {
    // Without `pull`, the pull is the normal of the inclined plane, not the cylinder axis.
    let e = err(&format!(
        "c = cylinder(10, 30)\nresult = c.faces(type=\"cylinder\").draft(15, {INCLINED})\n"
    ));
    assert_mentions_all(&e, &["cylindrical", "face at (", "axis", "pull"]);
    let e = err(
        "c = cylinder(10, 30)\n\
         result = c.faces(type=\"cylinder\").draft(15, plane(origin=[0, 0, 20], normal=[1, 0, 1]), pull=[1, 0, 1])\n",
    );
    assert_mentions_all(&e, &["cylindrical", "face at (", "axis", "pull"]);
}

#[test]
fn zero_pull_is_an_error_at_pull() {
    let e =
        err("blank = box(40, 30, 20)\nresult = blank.faces(\"#Z\").draft(5, XY, pull=[0, 0, 0])\n");
    assert_mentions_all(&e, &["pull", "zero"]);
    assert_eq!((e.line, e.col), (2, 41), "wrong position: {e}");
}

#[test]
fn pull_parallel_to_the_neutral_plane_is_an_error_at_pull() {
    let e = err("blank = box(40, 30, 20)\nresult = blank.faces(\"#Z\").draft(5, XY, pull=X)\n");
    assert_mentions_all(&e, &["pull", "parallel", "neutral"]);
    assert_eq!((e.line, e.col), (2, 41), "wrong position: {e}");
}

#[test]
fn spec_documents_pull() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    assert!(
        spec.contains("pull=Z"),
        "grammar/cad.ebnf does not document draft's pull"
    );
}
