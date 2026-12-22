//! T221 acceptance checks: `draft` of a round end face does not depend on the hidden seam of
//! the cylinder that made the face.
//!
//! Provenance of the volumes: quadrature with no CAD kernel (`slab`). A round end face of
//! radius r0 drafted by a about the plane y = 0, pull +Y, is a cone of radius
//! r(y) = r0 − y·tan(a) around the cylinder's axis. The section at the height y is a strip
//! that ends on the circle of radius r(y), so its area is ∫ x dz with
//! ∫₀ᶻ √(r² − z²) dz = (z·√(r² − z²) + r²·asin(z/r)) / 2. Simpson's rule over y, with
//! y = c + 8·sin θ on the rounds; 200 and 2000 steps agree to 1e-8 relative. The constants
//! are the same quadrature in Python (the first three also stand in issue #221).
//!
//! The profile `SEC` is the hull of the circle r 8 at y = 22 and the segment z = ±12 at y = 0.
//! Its side is the tangent z = 12 − m·y with |12 − 22·m| = 8·√(1 + m²); it touches the circle
//! at y = 22 + 8·m/√(1 + m²).

use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::mpsc;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{self, draft_builds, HANG_GUARD};
use cad_kernel::{GeomKind, Kernel, Metrics, OcctKernel, SubShape};
use cad_lang::{eval, LangError};

const SEC: &str = "\
yz = plane(origin=[0, 0, 0], normal=[1, 0, 0])
sec = hull([circle(8, at=[22, 0], plane=yz), [0, 12], [0, -12]])
";
const NEUTRAL: &str = "plane(origin=[0, 0, 0], normal=[0, 1, 0])";

/// The issue's reproducer with the cylinder turned by `turn` degrees about its own axis.
fn one_end(turn: u32, angle: f64) -> String {
    format!(
        "{SEC}body = extrude(sec, 40) & \
         cylinder(30, 40).rotate({turn}, axis=Z).rotate(-90, axis=X).move(10, -5, 0)\n\
         result = body.draft(body.faces(type=\"cylinder\", min_x=20), {angle}, {NEUTRAL})\n"
    )
}

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let n = 2000;
    let h = (b - a) / n as f64;
    let inner: f64 = (1..n)
        .map(|i| if i % 2 == 1 { 4.0 } else { 2.0 } * f(a + i as f64 * h))
        .sum();
    h / 3.0 * (f(a) + inner + f(b))
}

/// ∫₀ᶻ √(r² − s²) ds.
fn under_circle(r: f64, z: f64) -> f64 {
    (z * (r * r - z * z).sqrt() + r * r * (z / r).asin()) / 2.0
}

/// ∫ area(y, half width) dy over the profile `SEC`.
fn slab(area: impl Fn(f64, f64) -> f64) -> f64 {
    let (a, b, c) = (22.0 * 22.0 - 64.0, -2.0 * 12.0 * 22.0, 12.0 * 12.0 - 64.0);
    let m = (-b - f64::sqrt(b * b - 4.0 * a * c)) / (2.0 * a);
    let touch = 8.0 * m / (1.0 + m * m).sqrt();
    simpson(|y| area(y, 12.0 - m * y), 0.0, 22.0 + touch)
        + simpson(
            |t: f64| area(22.0 + 8.0 * t.sin(), 8.0 * t.cos()) * 8.0 * t.cos(),
            (touch / 8.0).asin(),
            FRAC_PI_2,
        )
}

fn tan5() -> f64 {
    (5.0 * PI / 180.0).tan()
}

/// The volume of `one_end` drafted by 5·`sign` degrees.
fn one_end_volume(sign: f64) -> f64 {
    slab(|y, h| 20.0 * h + 2.0 * under_circle(30.0 - sign * y * tan5(), h))
}

fn assert_volume(what: &str, m: &Metrics, want: f64) {
    assert!(m.valid, "{what}: valid");
    assert_eq!(m.solids, 1, "{what}: one solid");
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "{what}: got {}, expected {want}",
        m.volume
    );
}

#[test]
fn round_end_with_the_seam_in_the_face() {
    let want = one_end_volume(1.0);
    assert!((want - 20812.1196).abs() < 1e-4, "formula: {want}");
    let m = metrics(&one_end(0, 5.0));
    assert_volume("reproducer", &m, want);
    assert_eq!(m.face_types.cone, 1, "{:?}", m.face_types);
    assert_eq!(
        m.face_types.cylinder, 1,
        "only the R8 round: {:?}",
        m.face_types
    );
}

#[test]
fn round_end_for_every_turn_of_the_tool() {
    let want = one_end_volume(1.0);
    for turn in [0, 45, 90, 180, 270] {
        let m = metrics(&one_end(turn, 5.0));
        assert_volume(&format!("turned by {turn}"), &m, want);
        assert_eq!(m.faces, 6, "turned by {turn}");
    }
}

#[test]
fn round_end_drafted_the_other_way() {
    let want = one_end_volume(-1.0);
    assert!((want - 22074.8647).abs() < 1e-4, "formula: {want}");
    for turn in [0, 90, 180] {
        let m = metrics(&one_end(turn, -5.0));
        assert_volume(&format!("turned by {turn}"), &m, want);
        assert_eq!(m.face_types.cone, 1, "{:?}", m.face_types);
    }
}

#[test]
fn both_round_ends_in_one_call() {
    // Axes at x = 40 (the end at small x is its far side) and x = 30.
    let want = slab(|y, h| 4.0 * under_circle(30.0 - y * tan5(), h) - 20.0 * h);
    assert!((want - 25323.5218).abs() < 1e-4, "formula: {want}");
    let m = metrics(&format!(
        "{SEC}body = extrude(sec, 70) & (cylinder(30, 40).rotate(-90, axis=X).move(40, -5, 0) \
         & cylinder(30, 40).rotate(-90, axis=X).move(30, -5, 0))\n\
         result = body.draft(body.faces(type=\"cylinder\", radius=30), 5, {NEUTRAL})\n"
    ));
    assert_volume("two ends", &m, want);
    assert_eq!(m.face_types.cone, 2, "{:?}", m.face_types);
}

#[test]
fn round_end_of_a_slot_section() {
    // slot(40, 16): half width 8 for |y| <= 12, rounds r 8 around y = ±12.
    let area = |y: f64, h: f64| 20.0 * h + 2.0 * under_circle(30.0 - y * tan5(), h);
    let round = |side: f64| {
        simpson(
            |t: f64| area(side * (12.0 + 8.0 * t.sin()), 8.0 * t.cos()) * 8.0 * t.cos(),
            0.0,
            FRAC_PI_2,
        )
    };
    let want = simpson(|y| area(y, 8.0), -12.0, 12.0) + round(1.0) + round(-1.0);
    assert!((want - 23210.1797).abs() < 1e-4, "formula: {want}");
    let m = metrics(&format!(
        "yz = plane(origin=[0, 0, 0], normal=[1, 0, 0])\n\
         body = extrude(slot(40, 16, plane=yz), 40) & \
         cylinder(30, 60, center=true).rotate(90, axis=X).move(10, 0, 0)\n\
         result = body.draft(body.faces(type=\"cylinder\", radius=30), 5, {NEUTRAL})\n"
    ));
    assert_volume("slot", &m, want);
    assert_eq!(m.face_types.cone, 1, "{:?}", m.face_types);
}

/// The strip lies 26 beside the axis of an R40 cylinder, so the profile meets the cylinder
/// again about a quarter turn away from the end face, not opposite it. The seam turns through
/// the whole circle: it lies in the face, in that second place and between them.
#[test]
fn round_end_beside_the_axis_for_every_turn_of_the_tool() {
    let want = slab(|y, h| {
        let r = 40.0 - y * tan5();
        10.0 * h + under_circle(r, 26.0 + h) - under_circle(r, 26.0 - h)
    });
    assert!((want - 17811.4340).abs() < 1e-3, "formula: {want}");
    for side in [26, -26] {
        for turn in (0..360).step_by(20) {
            let m = metrics(&format!(
                "{SEC}body = extrude(sec, 60) & cylinder(40, 40).rotate({turn}, axis=Z)\
                 .rotate(-90, axis=X).move(5, -5, {side})\n\
                 result = body.draft(body.faces(type=\"cylinder\", radius=40), 5, {NEUTRAL})\n"
            ));
            assert_volume(&format!("side {side}, turned by {turn}"), &m, want);
        }
    }
}

/// One cylinder around the origin cuts both ends of the strip, so both ends are faces of the
/// same surface and meet the same R8 round. Drafted: both ends, or the one at x > 0.
#[test]
fn round_ends_of_one_cylinder_for_every_turn_of_the_tool() {
    for (radius, angle, height) in [(18.0, 5.0, 0.0), (30.0, -5.0, 0.0), (18.0, -5.0, 12.0)] {
        let drafted = |y: f64| radius - (y - height) * f64::tan(angle * PI / 180.0);
        let both = slab(|y, h| 4.0 * under_circle(drafted(y), h));
        let one = slab(|y, h| 2.0 * under_circle(drafted(y), h) + 2.0 * under_circle(radius, h));
        for turn in (0..360).step_by(30) {
            for (filter, want, cones) in [("", both, 2), (", min_x=5", one, 1)] {
                let m = metrics(&format!(
                    "{SEC}body = extrude(sec, 80).move(-40, 0, 0) & \
                     cylinder({radius}, 60, center=true).rotate({turn}, axis=Z).rotate(-90, axis=X)\n\
                     result = body.draft(body.faces(type=\"cylinder\", radius={radius}{filter}), \
                     {angle}, plane(origin=[0, {height}, 0], normal=[0, 1, 0]))\n"
                ));
                let what = format!("R{radius} by {angle} about y = {height}, turned by {turn}");
                assert_volume(&format!("{what}, {cones} drafted"), &m, want);
                assert_eq!(m.face_types.cone, cones, "{what}");
            }
        }
    }
}

/// One line per face or edge: kind, place, size and tags, sorted.
fn described(subs: Vec<SubShape>) -> Vec<String> {
    let mut out: Vec<String> = subs
        .iter()
        .map(|s| {
            // + 0.0 turns -0 into 0.
            let c = s.center.map(|v| (v * 1e3).round() / 1e3 + 0.0);
            format!("{:?} {c:?} {:.3} {:?}", s.kind, s.size, s.tags)
        })
        .collect();
    out.sort();
    out
}

#[test]
fn tags_equal_those_of_the_working_form() {
    let model = |turn| match eval(&OcctKernel, &one_end(turn, 5.0)) {
        Ok(m) => m,
        Err(e) => panic!("turned by {turn}: {e}"),
    };
    let (works, seam_in_face) = (model(90), model(0));
    let k = OcctKernel;
    let faces = k.faces(seam_in_face.result()).unwrap();
    for f in &faces {
        assert_eq!(
            f.tags.iter().any(|t| t == "result"),
            f.kind == GeomKind::Cone,
            "only the drafted face has the statement's tag: {f:?}"
        );
        assert!(f.tags.iter().any(|t| t == "body"), "keeps its tag: {f:?}");
    }
    assert_eq!(
        described(faces),
        described(k.faces(works.result()).unwrap()),
        "faces"
    );
    assert_eq!(
        described(k.edges(seam_in_face.result()).unwrap()),
        described(k.edges(works.result()).unwrap()),
        "edges"
    );
}

/// Evaluates `src` on a new thread, under a window that outlasts the hang guard, after
/// `setup`. Returns the error, if any, and the number of draft builds.
fn counted(src: &str, setup: fn()) -> (Option<LangError>, u64) {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let before = draft_builds();
        let _scope = Scope::start(2 * HANG_GUARD);
        setup();
        let error = eval(&OcctKernel, &owned).err();
        let _ = tx.send((error, draft_builds() - before));
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|e| panic!("{src:?} did not return: {e}"))
}

#[test]
fn a_draft_that_works_takes_one_build() {
    let (error, builds) = counted(&one_end(90, 5.0), || {});
    assert!(error.is_none(), "{error:?}");
    assert_eq!(builds, 1);
}

/// At 60° the cone is at y = 17 thinner than the strip (30 − 17·tan 60° = 0.6 against a half
/// width of 9), so it cannot end the strip there: no valid result exists.
#[test]
fn a_draft_with_no_valid_result_is_an_error_after_few_builds() {
    let (error, builds) = counted(&one_end(0, 60.0), || {});
    let error = error.expect("no valid result exists").to_string();
    assert!(error.contains("BRepCheck_Analyzer"), "{error}");
    assert!((2..=4).contains(&builds), "{builds} builds");
}

/// The draft's own limit covers all its builds: a second build that hangs uses it up, no
/// third one starts, and the error is the one of the first build.
#[test]
fn a_hang_in_a_further_build_ends_the_draft() {
    let (error, builds) = counted(&one_end(0, 5.0), || {
        // The draft's own limit stops the hang: keep it under the gate's switch.
        testing::set_limits_lifted(Some(false));
        testing::inject_hang_at("draft", 2);
    });
    let error = error.expect("the second build hangs").to_string();
    assert!(error.contains("BRepCheck_Analyzer"), "{error}");
    assert_eq!(builds, 2);
}

/// The time window of the run ends in the second build: that is the error.
#[test]
fn a_window_that_ends_in_a_further_build_is_a_time_limit_error() {
    let (error, builds) = counted(&one_end(0, 5.0), || {
        testing::inject_window_end_at("draft", 2);
    });
    let error = error.expect("the window ends").to_string();
    assert!(error.contains("within the time limit"), "{error}");
    assert_eq!(builds, 2);
}
