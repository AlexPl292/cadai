//! T220 acceptance checks: `hull(items)` takes any one-region profile of lines and arcs.
//!
//! Provenance of expected values: analytic, no CAD kernel. A profile area is the volume of the
//! profile extruded by 1 mm; an extruded profile with n edges has n + 2 faces.
//! - Disk r at distance d from a corner point: the tangent has the length √(d² − r²) and makes
//!   the angle acos(r/d) at the disk centre between the corner and the tangent point.
//! - Circular segment of radius R and half angle a: R²·(a − sin a·cos a).
//! - Round-ended bar, rounded rectangle, triangles, regular polygon: elementary formulas,
//!   written at each check.
//! - Mixed items (`mixed_items_match_a_dense_sample`): each arc is replaced by 20000 points on
//!   it, and the hull of all points comes from Andrew's monotone chain in this file. The
//!   sampled area is too small by at most r²·θ³/(12·n²) < 1e-5 for the sizes used.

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
    assert_eq!(m.solids, 1, "{src:?}");
    m
}

/// Area and edge count of the profile expression `expr`.
fn area_edges(expr: &str) -> (f64, usize) {
    let m = metrics(&format!("result = extrude({expr}, 1)\n"));
    (m.volume, m.faces - 2)
}

fn assert_hull(expr: &str, area: f64, edges: usize) {
    let (a, n) = area_edges(expr);
    assert!(
        (a - area).abs() <= 1e-7 * area,
        "{expr}: area {a}, expected {area}"
    );
    assert_eq!(n, edges, "{expr}: edges");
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

/// Area of the circular segment of radius `r` and half angle `a`.
fn segment(r: f64, a: f64) -> f64 {
    r * r * (a - a.sin() * a.cos())
}

#[test]
fn circle_and_polygon() {
    // The issue's reproducer. Rectangle 4 × 20, triangles from the corners (4, ±10) to the
    // circle centre (30, 0), tangents, sector.
    let d = 26f64.hypot(10.0);
    let l = (d * d - 25.0).sqrt();
    let theta = 2.0 * PI - 2.0 * 10f64.atan2(26.0) - 2.0 * (5.0 / d).acos();
    let want = 2.0 * (80.0 + 10.0 * 26.0 + 5.0 * l + 25.0 * theta / 2.0);
    assert!((want - 1023.2483).abs() < 1e-4, "{want}");
    let m = metrics(
        "result = extrude(hull([circle(5, at=[30, 0]), \
         polygon([[0, -10], [4, -10], [4, 10], [0, 10]])]), 2)\n",
    );
    assert!((m.volume - want).abs() < 1e-6 * want, "{m:?}");
    // 3 sides and 1 round end, 2 tangent lines.
    assert_eq!(m.faces, 8, "{m:?}");
}

#[test]
fn arc_counts_only_along_its_extent() {
    // Triangle (−20, 0), (20, 0), (0, −10) and the segment above the chord. The full circle
    // of the arc has radius 101.
    let want = 200.0 + segment(101.0, (20f64 / 101.0).asin());
    assert!((want - 253.4398).abs() < 1e-4, "{want}");
    assert_hull(
        "hull([polyline([[-20, 0], arc([0, 2], [20, 0]), [-20, 0]]), [0, -10]])",
        want,
        3,
    );
    // The same arc drawn the other way round.
    assert_hull(
        "hull([[0, -10], polyline([[20, 0], arc([0, 2], [-20, 0]), [20, 0]])])",
        want,
        3,
    );
}

#[test]
fn half_disk_and_a_point() {
    // Half disk x >= 0 of radius 10 and the triangle (0, ±10), (−10, 0). The full circle
    // would hold the point.
    assert_hull(
        "hull([circle(10) - rect(20, 40, at=[-10, 0]), [-10, 0]])",
        50.0 * PI + 100.0,
        3,
    );
}

#[test]
fn arc_over_180_degrees() {
    // A disk with a notch 4 high from its centre to the right: the hull closes the notch
    // with the chord at y = ±2, and cuts one segment of half angle asin(0.2).
    assert_hull(
        "hull([circle(10) - rect(20, 4, at=[10, 0]), [0, 0]])",
        100.0 * PI - segment(10.0, 0.2f64.asin()),
        2,
    );
}

#[test]
fn round_ended_bar_has_no_sliver() {
    let want = 300.0 + 12.5 * PI;
    assert_hull(
        "hull([circle(5, at=[30, 0]), rect(30, 10, at=[15, 0])])",
        want,
        4,
    );
    assert_hull(
        "hull([rect(30, 10, at=[15, 0]), circle(5, at=[30, 0])])",
        want,
        4,
    );
    // Turned by 30 degrees, where the coordinates have rounding noise.
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let at = |x: f64, y: f64| format!("[{}, {}]", x * c - y * s, x * s + y * c);
    assert_hull(
        &format!(
            "hull([circle(5, at={}), polygon([{}, {}, {}, {}])])",
            at(30.0, 0.0),
            at(0.0, -5.0),
            at(30.0, -5.0),
            at(30.0, 5.0),
            at(0.0, 5.0)
        ),
        want,
        4,
    );
}

#[test]
fn slot_items() {
    // Slot from x = −20 to 20 and a circle of its width up to x = 50: a slot of length 70.
    assert_hull(
        "hull([slot(40, 10), circle(5, at=[45, 0])])",
        600.0 + 25.0 * PI,
        4,
    );
}

#[test]
fn rounded_rectangles() {
    // Two rounded rectangles 20 × 10, r 2, 40 apart: one of 60 × 10.
    assert_hull(
        "hull([fillet2d(rect(20, 10, at=[0, 0]), 2), fillet2d(rect(20, 10, at=[40, 0]), 2)])",
        600.0 - (4.0 - PI) * 4.0,
        8,
    );
}

#[test]
fn regular_polygon_item() {
    // Hexagon with circumradius 10 (area 3·√3/2·R²) and the point (20, 0): the corner (10, 0)
    // is inside; the corners (5, ±h), h = 5·√3, stay. The triangle over the chord x = 5 is
    // 15·h instead of 5·h.
    let h = 5.0 * 3f64.sqrt();
    assert_hull(
        "hull([regular_polygon(20, 6), [20, 0]])",
        1.5 * 3f64.sqrt() * 100.0 + 10.0 * h,
        6,
    );
}

#[test]
fn concave_parts_and_holes_add_nothing() {
    // L-shape in a 30 × 30 square: the triangle (30, 10), (30, 30), (10, 30) stays out.
    assert_hull(
        "hull([polygon([[0, 0], [30, 0], [30, 10], [10, 10], [10, 30], [0, 30]]), [5, 5]])",
        900.0 - 200.0,
        5,
    );
    assert_hull(
        "hull([rect(40, 20, at=[0, 0]) - circle(5), [0, 0]])",
        800.0,
        4,
    );
}

#[test]
fn circle_with_a_hole_is_its_outer_disk() {
    assert_hull(
        "hull([circle(10) - circle(4), circle(10, at=[50, 0])])",
        1000.0 + 100.0 * PI,
        4,
    );
}

#[test]
fn profiles_on_another_plane_place_the_hull() {
    let m = metrics(
        "p = XZ.offset(7)\n\
         result = extrude(hull([rect(30, 10, plane=p, at=[15, 0]), \
         circle(5, at=[30, 0], plane=p)]), 2)\n",
    );
    let want = 2.0 * (300.0 + 12.5 * PI);
    assert!((m.volume - want).abs() < 1e-6 * want, "{m:?}");
    // The normal of XZ is −Y.
    assert!((m.bbox.min[1] + 9.0).abs() < 1e-6, "{m:?}");
    assert!((m.bbox.max[0] - 35.0).abs() < 1e-6, "{m:?}");
}

/// Convex hull area of points (Andrew's monotone chain).
fn chain_area(mut pts: Vec<[f64; 2]>) -> f64 {
    pts.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
    let half = |it: &mut dyn Iterator<Item = [f64; 2]>| {
        let mut h: Vec<[f64; 2]> = Vec::new();
        for p in it {
            while h.len() >= 2 {
                let (a, b) = (h[h.len() - 2], h[h.len() - 1]);
                if (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]) > 0.0 {
                    break;
                }
                h.pop();
            }
            h.push(p);
        }
        h.pop();
        h
    };
    let mut h = half(&mut pts.iter().copied());
    h.extend(half(&mut pts.iter().rev().copied()));
    let n = h.len();
    (0..n)
        .map(|i| {
            let (p, q) = (h[i], h[(i + 1) % n]);
            (p[0] * q[1] - p[1] * q[0]) / 2.0
        })
        .sum()
}

#[test]
fn mixed_items_match_a_dense_sample() {
    let mut seed = 220u64;
    let mut rnd = || {
        // Linear congruential generator (Knuth's MMIX constants).
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 11) as f64 / (1u64 << 53) as f64
    };
    const N: usize = 20000;
    for case in 0..60 {
        // Every second case is on a coarse grid: many common tangents and shared corners.
        let grid = case % 2 == 1;
        let mut num = |lo: f64, hi: f64, step: f64| {
            let v = lo + (hi - lo) * rnd();
            if grid {
                (v / step).round() * step
            } else {
                v
            }
        };
        let mut items = Vec::new();
        let mut pts = Vec::new();
        let mut kinds: Vec<usize> = (0..2 + case % 4).map(|k| (case / 4 + k) % 4).collect();
        // At least one item that is not a circle or a point.
        kinds[0] = 2 + case / 2 % 2;
        for kind in kinds {
            let c = [num(-30.0, 30.0, 5.0), num(-30.0, 30.0, 5.0)];
            let r = num(5.0, 15.0, 5.0);
            let on = |a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
            match kind {
                0 => {
                    items.push(format!("[{}, {}]", c[0], c[1]));
                    pts.push(c);
                }
                1 => {
                    items.push(format!("circle({r}, at=[{}, {}])", c[0], c[1]));
                    pts.extend((0..N).map(|i| on(2.0 * PI * i as f64 / N as f64)));
                }
                2 => {
                    let (w, a) = (num(5.0, 20.0, 5.0), num(0.0, PI, PI / 2.0));
                    let corners = [[-w, -r], [w, -r], [w, r], [-w, r]].map(|p| {
                        [
                            c[0] + p[0] * a.cos() - p[1] * a.sin(),
                            c[1] + p[0] * a.sin() + p[1] * a.cos(),
                        ]
                    });
                    let text = corners.map(|p| format!("[{}, {}]", p[0], p[1]));
                    items.push(format!("polygon([{}])", text.join(", ")));
                    pts.extend(corners);
                }
                _ => {
                    // The region between an arc and its chord.
                    let a0 = num(-PI, PI, PI / 2.0);
                    let sweep = num(0.6, 5.2, PI / 2.0);
                    let (p, m, q) = (on(a0), on(a0 + sweep / 2.0), on(a0 + sweep));
                    items.push(format!(
                        "polyline([[{}, {}], arc([{}, {}], [{}, {}]), [{}, {}]])",
                        p[0], p[1], m[0], m[1], q[0], q[1], p[0], p[1]
                    ));
                    pts.extend((0..=N).map(|i| on(a0 + sweep * i as f64 / N as f64)));
                }
            }
        }
        let expr = format!("hull([{}])", items.join(", "));
        let (got, want) = (area_edges(&expr).0, chain_area(pts));
        assert!(
            (got - want).abs() < 1e-4,
            "case {case}: {expr}: area {got}, expected {want}"
        );
    }
}

#[test]
fn radius_with_another_profile_is_an_error_at_the_item() {
    let e = err("result = hull([circle(10), rect(5, 5, at=[40, 0])], radius=80)\n");
    // `result = hull([` is 15 characters, `circle(10), ` 12.
    assert_eq!((e.line, e.col), (1, 28), "{e}");
    let m = e.message.to_lowercase();
    assert!(m.contains("radius") && m.contains("circle"), "{e}");
}

#[test]
fn spline_and_ellipse_edges_are_an_error_that_names_the_kind() {
    for (item, kind) in [
        (
            "polyline([[0, 0], [20, 0], spline([[25, 8], [0, 12]]), [0, 0]])",
            "spline",
        ),
        ("ellipse(20, 8)", "ellipse"),
    ] {
        let e = err(&format!("result = hull([circle(10), {item}])\n"));
        assert_eq!((e.line, e.col), (1, 28), "{e}");
        assert!(e.message.contains(kind), "{e}");
        let text = format!("{} {}", e.message, e.hint);
        for word in ["lines", "arcs"] {
            assert!(text.contains(word), "{text:?} lacks {word:?}");
        }
    }
}

#[test]
fn profile_on_another_plane_is_the_plane_error() {
    let e = err("result = hull([circle(10), rect(5, 5, plane=XZ)])\n");
    assert_eq!((e.line, e.col), (1, 28), "{e}");
    assert!(
        e.message.contains("is on the plane") && e.message.contains("but the hull is on"),
        "{e}"
    );
}

#[test]
fn spec_entry_names_the_profiles() {
    let ebnf = include_str!("../../../grammar/cad.ebnf");
    let start = ebnf.find("     hull(items").expect("hull entry");
    let entry: String = ebnf[start..]
        .lines()
        .enumerate()
        .take_while(|(k, l)| *k == 0 || l.starts_with("       "))
        .map(|(_, l)| format!("{l}\n"))
        .collect();
    for word in ["rect", "polygon", "slot", "lines and arcs", "spline"] {
        assert!(entry.contains(word), "no {word:?} in:\n{entry}");
    }
}
