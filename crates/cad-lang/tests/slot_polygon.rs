//! T060 acceptance checks: `slot`, `slot_center` and `regular_polygon` profiles.
//!
//! Provenance of expected values: analytic. A profile area is measured as the volume of the
//! profile extruded by 1 mm.
//! - slot of overall length L and width w: a rectangle (L − w) × w plus two half disks of
//!   radius w/2: A = (L − w)·w + π·(w/2)². The centre-to-centre distance is L − w.
//! - regular n-gon with circumradius R: A = ½·n·R²·sin(2π/n); hexagon 3√3/2·R².
//!   Across flats f (twice the inradius) the circumradius is R = (f/2)/cos(π/n); for the
//!   hexagon A = 2√3·(f/2)².
//! - hexagon with one vertex on local +x: bbox x = 2R, y = 2R·cos(30°) = √3·R. Turned by 30°,
//!   x and y swap.
//! - a sharp square corner rounded with radius r loses r²·(1 − π/4).
//! - pad / pocket of a profile on a box face add / remove area × depth.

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

/// Metrics of the profile expression `expr` extruded by 1 (volume = area).
fn extruded(expr: &str) -> Metrics {
    let m = metrics(&format!("result = extrude({expr}, 1)\n"));
    assert_eq!(m.solids, 1, "{expr}");
    m
}

fn area(expr: &str) -> f64 {
    extruded(expr).volume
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

fn assert_size(m: &Metrics, x: f64, y: f64) {
    assert_close(m.bbox.max[0] - m.bbox.min[0], x);
    assert_close(m.bbox.max[1] - m.bbox.min[1], y);
}

fn assert_centre(m: &Metrics, x: f64, y: f64) {
    assert_close((m.bbox.max[0] + m.bbox.min[0]) / 2.0, x);
    assert_close((m.bbox.max[1] + m.bbox.min[1]) / 2.0, y);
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

/// Area of a slot with overall length `l` and width `w`; see the header.
fn slot_area(l: f64, w: f64) -> f64 {
    (l - w) * w + PI * (w / 2.0).powi(2)
}

#[test]
fn slot_overall_length() {
    let m = extruded("slot(20, 8)");
    assert_close(m.volume, slot_area(20.0, 8.0));
    assert_size(&m, 20.0, 8.0);
    assert_centre(&m, 0.0, 0.0);
    // 2 lines + 2 arcs: 4 side faces + top + bottom.
    assert_eq!(m.faces, 6, "{m:?}");
    assert_close(area("slot_overall(20, 8)"), slot_area(20.0, 8.0));
    assert_close(area("slot(length=20, width=8)"), slot_area(20.0, 8.0));
}

#[test]
fn slot_center_to_center() {
    let m = extruded("slot_center(12, 8)");
    assert_close(m.volume, slot_area(20.0, 8.0));
    assert_size(&m, 20.0, 8.0);
    assert_close(area("slot_center_to_center(12, 8)"), slot_area(20.0, 8.0));
}

#[test]
fn slot_angle_and_position() {
    let m = extruded("slot(20, 8, angle=90)");
    assert_size(&m, 8.0, 20.0);
    let m = extruded("slot_center(8, 6.6, at=[15, -4])");
    assert_close(m.volume, slot_area(14.6, 6.6));
    assert_size(&m, 14.6, 6.6);
    assert_centre(&m, 15.0, -4.0);
    // 45°: the arc centres are at ±5·(cos 45°, sin 45°); bbox = centre distance projected on
    // each axis + width.
    let m = extruded("slot_center(10, 4, angle=45)");
    let d = 10.0 * (PI / 4.0).cos();
    assert_size(&m, d + 4.0, d + 4.0);
}

#[test]
fn slot_on_a_plane() {
    // On XZ: local x = +X, local y = +Z, extrude along -Y.
    let m = extruded("slot(20, 8, plane=XZ)");
    assert_close(m.bbox.max[0] - m.bbox.min[0], 20.0);
    assert_close(m.bbox.max[2] - m.bbox.min[2], 8.0);
}

#[test]
fn regular_polygon_circumscribed() {
    let r: f64 = 5.5;
    let m = extruded("regular_polygon(11, 6)");
    assert_close(m.volume, 3.0 * 3f64.sqrt() / 2.0 * r * r);
    // One vertex on local +x.
    assert_size(&m, 2.0 * r, 3f64.sqrt() * r);
    assert_centre(&m, 0.0, 0.0);
    assert_eq!(m.faces, 8, "{m:?}");
    // Square of circumradius 10: area 2·R².
    assert_close(area("regular_polygon(20, 4)"), 200.0);
    // Pentagon: ½·n·R²·sin(2π/n).
    assert_close(
        area("regular_polygon(diameter=20, sides=5)"),
        0.5 * 5.0 * 100.0 * (2.0 * PI / 5.0).sin(),
    );
}

#[test]
fn regular_polygon_across_flats() {
    let f: f64 = 5.5;
    let m = extruded("regular_polygon(11, 6, across_flats=true)");
    assert_close(m.volume, 2.0 * 3f64.sqrt() * f * f);
    let r = f / (PI / 6.0).cos();
    assert_size(&m, 2.0 * r, 11.0);
}

#[test]
fn regular_polygon_angle_and_position() {
    let r: f64 = 5.5;
    let m = extruded("regular_polygon(11, 6, angle=30)");
    assert_size(&m, 3f64.sqrt() * r, 2.0 * r);
    // The centre is the polygon centre (also for an odd number of sides).
    let m = extruded("regular_polygon(11, 6, at=[10, 5])");
    assert_centre(&m, 10.0, 5.0);
    let m = extruded("regular_polygon(20, 3, at=[10, 5])");
    // Triangle with a vertex on +x: x from centre − R/2 to centre + R.
    assert_close(m.bbox.min[0], 10.0 - 5.0);
    assert_close(m.bbox.max[0], 10.0 + 10.0);
    assert_close((m.bbox.max[1] + m.bbox.min[1]) / 2.0, 5.0);
}

#[test]
fn work_with_pad_and_pocket() {
    // Box 40 × 20 × 10, slot padded 5 on top, hexagon pocketed 3 from the bottom face plane.
    let m = metrics(
        "b = box(40, 20, 10)\n\
         p = b.pad(slot(20, 8, at=[20, 10], plane=XY.offset(10)), 5)\n\
         result = p.pocket(regular_polygon(10, 6, at=[20, 10], plane=XY.offset(10)), 3)\n",
    );
    let slot = slot_area(20.0, 8.0);
    let hex = 3.0 * 3f64.sqrt() / 2.0 * 25.0;
    // The pocket cuts against the plane normal: z 7..10 of the box. The pad (z 10..15) stays.
    assert_close(m.volume, 8000.0 + slot * 5.0 - hex * 3.0);
    assert_eq!(m.solids, 1);
}

#[test]
fn work_with_profile_booleans_and_fillet2d() {
    assert_close(
        area("slot(20, 8) - circle(2)"),
        slot_area(20.0, 8.0) - PI * 4.0,
    );
    assert_close(
        area("regular_polygon(20, 4) + slot(40, 4)"),
        // Square |x| + |y| ≤ 10 (area 200), slot |y| ≤ 2 from x −20 to 20 (area 36·4 + 4π).
        // Overlap: ∫ over |y| ≤ 2 of 2·(10 − |y|) dy = 2·(40 − 4) = 72.
        200.0 + (144.0 + 4.0 * PI) - 72.0,
    );
    // Square of circumradius 10, side 10√2, all corners rounded r 2.
    assert_close(
        area("fillet2d(regular_polygon(20, 4, angle=45), 2)"),
        200.0 - 4.0 * 4.0 * (1.0 - PI / 4.0),
    );
}

#[test]
fn slot_with_a_bad_width_is_an_error() {
    let e = err("result = slot(20, 0)\n");
    // At the width argument.
    assert_eq!((e.line, e.col), (1, 19), "{e}");
    assert_mentions_all(&e, &["slot", "width"]);
    let e = err("result = slot_center(12, -1)\n");
    assert_eq!((e.line, e.col), (1, 26), "{e}");
    assert_mentions_all(&e, &["slot_center", "width"]);
}

#[test]
fn slot_shorter_than_its_width_is_an_error() {
    let e = err("result = slot(6, 8)\n");
    // At the length argument.
    assert_eq!((e.line, e.col), (1, 15), "{e}");
    assert_mentions_all(&e, &["slot", "length", "width"]);
}

#[test]
fn polygon_with_too_few_sides_is_an_error() {
    let e = err("result = regular_polygon(10, 2)\n");
    // At the sides argument.
    assert_eq!((e.line, e.col), (1, 30), "{e}");
    assert_mentions_all(&e, &["regular_polygon", "sides", "3"]);
}

#[test]
fn polygon_with_fractional_sides_is_an_error() {
    let e = err("result = regular_polygon(10, 5.5)\n");
    assert_eq!((e.line, e.col), (1, 30), "{e}");
    assert_mentions_all(&e, &["regular_polygon", "sides", "whole"]);
}

#[test]
fn polygon_sides_are_required() {
    // No hidden hexagon default.
    let e = err("result = regular_polygon(10)\n");
    assert_mentions_all(&e, &["sides"]);
}

// Review checks: a huge side count must not hang; near-degenerate sizes get the builtin's
// own error, not the kernel's "repeated point" advice (the user gave no points).

#[test]
fn polygon_with_a_huge_side_count_is_an_error() {
    let e = err("result = regular_polygon(10, 1e12)\n");
    assert_eq!((e.line, e.col), (1, 30), "{e}");
    assert_mentions_all(&e, &["regular_polygon", "sides"]);
}

#[test]
fn near_degenerate_sizes_get_the_builtin_error() {
    for src in [
        "result = slot(8.0000000001, 8)\n",
        "result = slot_center(1e-12, 8)\n",
        "result = regular_polygon(1e-9, 6)\n",
    ] {
        let e = err(src);
        let text = e.to_string().to_lowercase();
        assert!(!text.contains("repeated point"), "{src:?}: {text}");
        assert_eq!(
            (e.line, e.col),
            (1, 10 + src[9..].find('(').unwrap() + 1),
            "{e}"
        );
    }
}
