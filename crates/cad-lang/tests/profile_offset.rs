//! T057 acceptance checks: `outline(face)` takes a planar face as a profile, and
//! `offset2d(profile, d)` grows (d > 0) or shrinks (d < 0) a profile.
//!
//! Provenance of expected values: analytic. A profile area is measured as the volume of the
//! profile extruded by 1 mm.
//! - rect 60 × 40 shrunk by 3: a rect 54 × 34, area 1836.
//! - rect 60 × 40 grown by 5 with round joins: the Minkowski sum with a disk r 5,
//!   area A + P·d + π·d² = 2400 + 200·5 + 25π.
//! - rect 60 × 40 grown by 5 with sharp joins: a rect 70 × 50, area 3500.
//! - circle r 10 grown / shrunk by 2: circles r 12 / r 8.
//! - ring r 20 / r 10 grown by 2: outer r 22, hole r 8 (holes move the other way).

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
    let m = OcctKernel.metrics(ok(src).result()).unwrap();
    assert!(m.valid, "invalid result for {src:?}");
    m
}

/// Area of the profile expression `expr`: the volume of the profile extruded by 1.
fn area(prelude: &str, expr: &str) -> f64 {
    metrics(&format!("{prelude}result = extrude({expr}, 1)\n")).volume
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

#[test]
fn rect_shrinks_by_the_offset() {
    for expr in [
        "offset2d(rect(60, 40), -3)",
        "rect(60, 40).offset2d(-3)",
        "offset_2d(rect(60, 40), -3)",
        "offset_profile(rect(60, 40), distance=-3)",
        "inset(rect(60, 40), 3)",
        "rect(60, 40).inset(3)",
        "rect(60, 40).offset(-3)",
    ] {
        assert_close(area("", expr), 54.0 * 34.0);
    }
}

#[test]
fn rect_grows_with_round_or_sharp_corners() {
    let round = 2400.0 + 2.0 * (60.0 + 40.0) * 5.0 + PI * 25.0;
    assert_close(area("", "rect(60, 40).offset2d(5)"), round);
    assert_close(area("", "rect(60, 40).offset2d(5, kind=\"arc\")"), round);
    assert_close(
        area("", "rect(60, 40).offset2d(5, kind=\"intersection\")"),
        70.0 * 50.0,
    );
}

#[test]
fn grown_rect_keeps_its_place() {
    let m = metrics("result = extrude(rect(60, 40).offset2d(5, kind=\"intersection\"), 1)\n");
    let close = |a: f64, b: f64| (a - b).abs() < 1e-6;
    assert!(
        close(m.bbox.min[0], -5.0) && close(m.bbox.min[1], -5.0),
        "{m:?}"
    );
    assert!(
        close(m.bbox.max[0], 65.0) && close(m.bbox.max[1], 45.0),
        "{m:?}"
    );
}

#[test]
fn circle_grows_and_shrinks() {
    assert_close(area("", "circle(10).offset2d(2)"), PI * 144.0);
    assert_close(area("", "circle(10).offset2d(-2)"), PI * 64.0);
}

const TUBE: &str = "tube = cylinder(20, 10) - cylinder(10, 10)\n";

#[test]
fn outline_of_a_face_with_a_hole() {
    assert_close(
        area(TUBE, "outline(tube.face(\">Z\"))"),
        PI * (400.0 - 100.0),
    );
    assert_close(
        area(TUBE, "tube.face(\">Z\").outline()"),
        PI * (400.0 - 100.0),
    );
    assert_close(area(TUBE, "face_profile(tube.face(\">Z\"))"), PI * 300.0);
    assert_close(area(TUBE, "convert(tube.face(\">Z\"))"), PI * 300.0);
}

#[test]
fn ring_grows_and_its_hole_shrinks() {
    assert_close(
        area(TUBE, "outline(tube.face(\">Z\")).offset2d(2)"),
        PI * (22.0 * 22.0 - 8.0 * 8.0),
    );
}

const BLANK: &str = "blank = box(60, 40, 10)\n";

#[test]
fn pocket_with_a_wall_that_follows_the_outline() {
    let want = 24000.0 - 1836.0 * 7.0;
    for line in [
        "result = blank.pocket(outline(blank.face(\">Z\")).offset2d(-3), 7)\n",
        "result = blank.pocket(blank.face(\">Z\").outline().inset(3), 7)\n",
    ] {
        let m = metrics(&format!("{BLANK}{line}"));
        assert_close(m.volume, want);
        assert_eq!(m.solids, 1);
    }
}

#[test]
fn outline_pad_grows_from_the_face() {
    let m = metrics(&format!(
        "{BLANK}result = blank.pad(outline(blank.face(\">Z\")), 5)\n"
    ));
    assert_close(m.volume, 24000.0 + 12000.0);
    assert!((m.bbox.max[2] - 15.0).abs() < 1e-6, "{m:?}");
}

#[test]
fn offset_still_moves_planes() {
    // `offset` of a plane keeps its meaning: an offset sketch plane.
    let m = metrics("result = extrude(rect(10, 10, plane=XY.offset(5)), 2)\n");
    assert!((m.bbox.min[2] - 5.0).abs() < 1e-9, "{m:?}");
}

#[test]
fn offset_that_removes_the_whole_profile_is_an_error() {
    let src = "result = rect(10, 10).offset2d(-6)\n";
    let e = err(src);
    assert_eq!((e.line, e.col), (1, 23), "{e}");
    assert_mentions_all(&e, &["offset2d", "-6"]);
}

#[test]
fn outline_of_a_curved_face_is_an_error() {
    let src = "c = cylinder(10, 20)\nresult = outline(c.faces(type=\"cylinder\"))\n";
    let e = err(src);
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["outline", "planar", "cylinder"]);
}

#[test]
fn outline_of_several_faces_is_an_error() {
    let src = format!("{BLANK}result = outline(blank.faces(\"#Z\"))\n");
    let e = err(&src);
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["outline", "one", "4 faces"]);
}

#[test]
fn outline_of_edges_is_an_error() {
    let src = format!("{BLANK}result = outline(blank.edges(\">Z\"))\n");
    let e = err(&src);
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["outline", "face"]);
}

#[test]
fn zero_offset_is_an_error() {
    let e = err("result = rect(10, 10).offset2d(0)\n");
    // At the argument.
    assert_eq!((e.line, e.col), (1, 32), "{e}");
    assert_mentions_all(&e, &["offset2d", "distance"]);
}

#[test]
fn unknown_join_kind_is_an_error() {
    let e = err("result = rect(10, 10).offset2d(2, kind=\"banana\")\n");
    assert_eq!((e.line, e.col), (1, 35), "{e}");
    assert_mentions_all(&e, &["banana", "arc", "intersection"]);
}

#[test]
fn failed_offset_keeps_nothing() {
    // A session keeps the last good model; the language level shows it as an error with no
    // partial result: the failing statement does not bind its name.
    let src = "a = rect(10, 10)\nb = a.offset2d(-6)\nresult = extrude(b, 1)\n";
    let e = err(src);
    assert_eq!(e.line, 2, "{e}");
}

/// Review check: growing a ring until its hole closes fills the hole (Minkowski sum of the
/// ring with a disk r d), so the area is the grown outer disk, π·22². Analytic.
#[test]
fn grown_offset_that_closes_a_hole_fills_it() {
    for (hole, d) in [(1.0, 2.0), (1.0, 1.5), (2.0, 2.5)] {
        let prelude = format!("t = cylinder(20, 10) - cylinder({hole}, 10)\n");
        let outer: f64 = 20.0 + d;
        assert_close(
            area(&prelude, &format!("t.face(\">Z\").outline().offset2d({d})")),
            PI * outer * outer,
        );
    }
}
