//! T189 acceptance checks: CAD-viewport look of the PNG preview (neutral colour, smooth
//! shading, B-rep edge lines, anti-aliasing, determinism).
//!
//! Provenance of expected values: analytic. Pixel positions come from the documented iso
//! projection (eye (1,−1,1)/√3, screen right (1,1,0)/√2, up (−1,1,2)/√6) and framing rule
//! (`0.8 · cell / max(u extent, v extent)`, centered) applied to the exact part dimensions.
//! Colour bounds come from the acceptance criteria of T189; the smooth-shading bound is
//! derived next to its check. Nothing is taken from a rendered image.

use cad_kernel::preview::{encode_png, render_part, Image, Layout, View, BACKGROUND};
use cad_kernel::{Kernel, Mesh, OcctKernel, OcctShape};

const K: OcctKernel = OcctKernel;
/// Mesh deflection, mm.
const TOL: f64 = 0.01;
/// Cell size, px.
const S: f64 = 400.0;

type Lines = Vec<Vec<[f64; 3]>>;

fn part(shape: &OcctShape, tol: f64) -> (Mesh, Lines) {
    (
        K.mesh(shape, tol).unwrap(),
        K.edge_lines(shape, tol).unwrap(),
    )
}

fn iso(shape: &OcctShape, tol: f64) -> Image {
    let (m, e) = part(shape, tol);
    render_part(&m, &e, Layout::Single(View::Iso), S as u32).unwrap()
}

/// Luminance (Rec. 601) of a pixel, 0..255.
fn lum(p: [u8; 3]) -> f64 {
    0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64
}

/// HSV saturation of a pixel.
fn saturation(p: [u8; 3]) -> f64 {
    let max = *p.iter().max().unwrap() as f64;
    let min = *p.iter().min().unwrap() as f64;
    if max == 0.0 {
        0.0
    } else {
        (max - min) / max
    }
}

/// Iso screen coordinates (u, v) of a model point, mm.
fn uv(p: [f64; 3]) -> (f64, f64) {
    let (r2, r6) = (2f64.sqrt(), 6f64.sqrt());
    ((p[0] + p[1]) / r2, (-p[0] + p[1] + 2.0 * p[2]) / r6)
}

/// Iso framing of a single view: the analytic (u, v) bounds of the part.
struct Frame {
    u_lo: f64,
    v_hi: f64,
    x0: f64,
    y0: f64,
    scale: f64,
}

impl Frame {
    fn new(u: (f64, f64), v: (f64, f64)) -> Frame {
        let (w, h) = (u.1 - u.0, v.1 - v.0);
        let scale = 0.8 * S / w.max(h);
        Frame {
            u_lo: u.0,
            v_hi: v.1,
            x0: (S - w * scale) / 2.0,
            y0: (S - h * scale) / 2.0,
            scale,
        }
    }

    /// Pixel position (x right, y down, continuous) of screen point (u, v).
    fn px(&self, (u, v): (f64, f64)) -> (f64, f64) {
        (
            self.x0 + (u - self.u_lo) * self.scale,
            self.y0 + (self.v_hi - v) * self.scale,
        )
    }

    /// Screen point (u, v) of the center of pixel (i, j).
    fn uv_of(&self, i: u32, j: u32) -> (f64, f64) {
        (
            self.u_lo + (i as f64 + 0.5 - self.x0) / self.scale,
            self.v_hi - (j as f64 + 0.5 - self.y0) / self.scale,
        )
    }
}

/// Box 30 (X) × 10 (Y) × 20 (Z) at the origin; iso bounds: u = (x+y)/√2 ∈ [0, 40/√2],
/// v = (−x+y+2z)/√6 ∈ [−30/√6 at (30,0,0), 50/√6 at (0,10,20)].
fn box_frame() -> Frame {
    let r6 = 6f64.sqrt();
    Frame::new((0.0, 40.0 / 2f64.sqrt()), (-30.0 / r6, 50.0 / r6))
}

fn the_box() -> OcctShape {
    K.make_box(30.0, 10.0, 20.0).unwrap()
}

/// Mean colour of the 5 × 5 pixels around pixel position `(x, y)`.
fn mean_5x5(img: &Image, (x, y): (f64, f64)) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for dj in -2..=2 {
        for di in -2..=2 {
            let p = img.pixel((x as i64 + di) as u32, (y as i64 + dj) as u32);
            for k in 0..3 {
                sum[k] += p[k] as f64 / 25.0;
            }
        }
    }
    sum
}

/// Smallest luminance in the `(2r+1)²` pixels around pixel position `(x, y)`.
fn min_lum(img: &Image, (x, y): (f64, f64), r: i64) -> f64 {
    let mut m = f64::INFINITY;
    for dj in -r..=r {
        for di in -r..=r {
            m = m.min(lum(
                img.pixel((x as i64 + di) as u32, (y as i64 + dj) as u32)
            ));
        }
    }
    m
}

/// A pixel darker than this is an edge-line pixel; face shades stay above it.
const DARK: f64 = 100.0;

// ---------- colour and light ----------

#[test]
fn box_faces_are_neutral_grey_with_three_clear_shades() {
    let img = iso(&the_box(), TOL);
    let f = box_frame();
    // Lit part pixels: every part pixel brighter than an edge line.
    let mut lit = 0;
    for j in 0..img.height {
        for i in 0..img.width {
            let p = img.pixel(i, j);
            if p != BACKGROUND && lum(p) > DARK {
                lit += 1;
                assert!(
                    saturation(p) <= 0.15,
                    "pixel ({i},{j}) {p:?} has HSV saturation {:.3} > 0.15",
                    saturation(p)
                );
            }
        }
    }
    assert!(
        lit > 20_000,
        "the box must cover many lit pixels, got {lit}"
    );
    // Face centers of the three visible faces (+X, −Y, +Z).
    let centers = [
        ("+X", [30.0, 5.0, 10.0]),
        ("-Y", [15.0, 0.0, 10.0]),
        ("+Z", [15.0, 5.0, 20.0]),
    ];
    let shades: Vec<(&str, f64)> = centers
        .iter()
        .map(|&(n, p)| {
            let c = mean_5x5(&img, f.px(uv(p)));
            (n, lum([c[0] as u8, c[1] as u8, c[2] as u8]))
        })
        .collect();
    for a in 0..3 {
        assert!(
            shades[a].1 > DARK && shades[a].1 < 255.0,
            "face {} shade {:.1} must be lit and not white",
            shades[a].0,
            shades[a].1
        );
        for b in a + 1..3 {
            assert!(
                (shades[a].1 - shades[b].1).abs() >= 10.0,
                "faces {} and {} must differ in luminance by >= 10, got {shades:?}",
                shades[a].0,
                shades[b].0
            );
        }
    }
}

// ---------- smooth shading ----------

/// Cylinder r 10, h 20 on the XY plane; iso bounds: u = 10·sin(θ+π/4) ∈ [−10, 10],
/// v = (10√2·sin(θ−π/4) + 2z)/√6 ∈ [−10√2/√6, (40 + 10√2)/√6].
fn cylinder_frame() -> Frame {
    let (r2, r6) = (2f64.sqrt(), 6f64.sqrt());
    Frame::new((-10.0, 10.0), (-10.0 * r2 / r6, (40.0 + 10.0 * r2) / r6))
}

/// Visible side point of the cylinder at screen (u, v): θ + π/4 = asin(u/10) on the
/// front branch, x − y = 10√2·cos(θ+π/4), z = (v√6 + x − y)/2.
fn side_z(u: f64, v: f64) -> f64 {
    let c = (1.0 - (u / 10.0).powi(2)).max(0.0).sqrt();
    (v * 6f64.sqrt() + 10.0 * 2f64.sqrt() * c) / 2.0
}

#[test]
fn cylinder_side_is_shaded_smoothly() {
    // Coarse mesh (deflection 0.05 mm → facets 2·acos(1 − 0.005) ≈ 0.2 rad wide), so flat
    // facets would jump by far more than the bound.
    let img = iso(&K.make_cylinder(10.0, 20.0).unwrap(), 0.05);
    let f = cylinder_frame();
    // Bound. The shade is a function of the normal that changes by at most 255 per radian
    // of normal rotation (base colour <= 255 times diffuse weights that sum to <= 1, each
    // term max(0, n·L) is 1-Lipschitz in the normal angle). On the side, n = (cos θ, sin θ,
    // 0) and u = 10·sin(θ+π/4), so dθ/du = 1/(10·cos(θ+π/4)); one pixel is 1/scale mm.
    // The region |u| <= 8 has cos(θ+π/4) >= 0.6; a triangle at its border reaches |u| = 8.5,
    // cos >= 0.527. Vertical neighbours keep θ. Step <= 255 / (10·0.527·scale), plus 2 for
    // rounding and the interpolation between mesh normals.
    let bound = 255.0 / (10.0 * 0.527 * f.scale) + 2.0;
    let region = |i: u32, j: u32| {
        let (u, v) = f.uv_of(i, j);
        let z = side_z(u, v);
        u.abs() <= 8.0 && (3.0..=17.0).contains(&z)
    };
    let mut pairs = 0;
    let mut worst = (0.0, (0, 0));
    for j in 0..img.height - 1 {
        for i in 0..img.width - 1 {
            if !region(i, j) {
                continue;
            }
            for (a, b) in [(i + 1, j), (i, j + 1)] {
                if !region(a, b) {
                    continue;
                }
                pairs += 1;
                let (p, q) = (img.pixel(i, j), img.pixel(a, b));
                let d = (0..3)
                    .map(|k| (p[k] as f64 - q[k] as f64).abs())
                    .fold(0.0, f64::max);
                if d > worst.0 {
                    worst = (d, (i, j));
                }
            }
        }
    }
    assert!(
        pairs > 10_000,
        "the region must hold many pixels, got {pairs}"
    );
    assert!(
        worst.0 <= bound,
        "neighbouring pixels on the cylinder side differ by {} at {:?}; bound {bound:.2}",
        worst.0,
        worst.1
    );
}

#[test]
fn cylinder_silhouette_is_drawn_and_its_seam_is_not() {
    let img = iso(&K.make_cylinder(10.0, 20.0).unwrap(), TOL);
    let f = cylinder_frame();
    let r6 = 6f64.sqrt();
    // Silhouette generators at z = 10: θ = π/4 → u = 10, θ = −3π/4 → u = −10; v = 20/√6.
    // The line lies on the part side: look up to 2 px inside.
    for (u, inward) in [(10.0, -1.0), (-10.0, 1.0)] {
        let (x, y) = f.px((u, 20.0 / r6));
        let darkest = (0..=2)
            .map(|k| lum(img.pixel((x + inward * (k as f64 + 0.5)) as u32, y as u32)))
            .fold(f64::INFINITY, f64::min);
        assert!(
            darkest < DARK,
            "silhouette at u = {u}: no dark pixel within 2 px inside ({x:.1}, {y:.1}), \
             darkest {darkest:.1}"
        );
    }
    // Seam at θ = 0: (10, 0, z), u = 10/√2, v = (−10 + 2z)/√6; z = 10.
    let (x, y) = f.px((10.0 / 2f64.sqrt(), 10.0 / r6));
    let m = min_lum(&img, (x, y), 3);
    assert!(
        m > DARK,
        "the seam at ({x:.1}, {y:.1}) must not be drawn; darkest pixel {m:.1}"
    );
}

// ---------- edge lines ----------

#[test]
fn edge_lines_leave_out_seams() {
    // analytic: a box has 12 straight edges between its corners.
    let lines = K.edge_lines(&the_box(), TOL).unwrap();
    assert_eq!(lines.len(), 12, "box edges");
    let corner = |p: [f64; 3]| {
        [(p[0], 30.0), (p[1], 10.0), (p[2], 20.0)]
            .iter()
            .all(|&(c, m)| c.abs() < 1e-7 || (c - m).abs() < 1e-7)
    };
    for l in &lines {
        assert!(l.len() >= 2, "a polyline has at least 2 points");
        assert!(
            corner(l[0]) && corner(l[l.len() - 1]),
            "box edge must run between corners: {l:?}"
        );
    }
    // analytic: a cylinder r 10 h 20 has two circle edges (z = 0, z = 20) and a seam;
    // the seam is left out.
    let lines = K
        .edge_lines(&K.make_cylinder(10.0, 20.0).unwrap(), TOL)
        .unwrap();
    assert_eq!(lines.len(), 2, "cylinder: two circles, no seam");
    let mut zs: Vec<f64> = lines.iter().map(|l| l[0][2]).collect();
    zs.sort_by(f64::total_cmp);
    assert!(
        (zs[0]).abs() < 1e-7 && (zs[1] - 20.0).abs() < 1e-7,
        "{zs:?}"
    );
    for l in &lines {
        assert!(l.len() > 8, "a circle polyline has many points");
        for p in l {
            let r = p[0].hypot(p[1]);
            assert!((r - 10.0).abs() < 1e-6, "circle point {p:?} off r 10");
            assert!(
                (p[2] - l[0][2]).abs() < 1e-7,
                "circle point {p:?} off its plane"
            );
        }
    }
}

#[test]
fn box_shows_visible_edges_as_thin_dark_lines_and_hides_the_rest() {
    let img = iso(&the_box(), TOL);
    let f = box_frame();
    let c = |x: f64, y: f64, z: f64| [x, y, z];
    // Visible edges (iso eye (1,−1,1)): the 9 edges that do not touch the hidden corner
    // (0, 10, 0), the corner with the smallest x − y + z. Midpoints:
    let visible = [
        c(15.0, 0.0, 0.0),
        c(15.0, 0.0, 20.0),
        c(15.0, 10.0, 20.0),
        c(0.0, 5.0, 20.0),
        c(30.0, 5.0, 0.0),
        c(30.0, 5.0, 20.0),
        c(0.0, 0.0, 10.0),
        c(30.0, 0.0, 10.0),
        c(30.0, 10.0, 10.0),
    ];
    for m in visible {
        let p = f.px(uv(m));
        let d = min_lum(&img, p, 1);
        assert!(
            d < DARK,
            "visible edge midpoint {m:?} at ({:.1}, {:.1}) must be dark, got {d:.1}",
            p.0,
            p.1
        );
    }
    // Hidden edges: the 3 edges at (0, 10, 0). Each point lies behind the −Y face interior,
    // far from every visible edge: (15,10,0) behind (25,0,10), (0,5,0) behind (5,0,5),
    // (0,10,4) behind (10,0,14). (The midpoint (0,10,10) of the vertical edge projects onto
    // the visible edge point (10,0,20), so that edge is checked at z = 4.)
    for m in [c(15.0, 10.0, 0.0), c(0.0, 5.0, 0.0), c(0.0, 10.0, 4.0)] {
        let p = f.px(uv(m));
        let d = min_lum(&img, p, 2);
        assert!(
            d > DARK,
            "hidden edge midpoint {m:?} at ({:.1}, {:.1}) must not be drawn, darkest {d:.1}",
            p.0,
            p.1
        );
    }
    // Width: the vertical edge (30, 0, z) at z = 10 is a vertical screen line at
    // u = 30/√2; count the dark pixels of its row within ±6 px.
    let (x, y) = f.px(uv([30.0, 0.0, 10.0]));
    let dark = (-6..=6)
        .filter(|&k| lum(img.pixel((x as i64 + k) as u32, y as u32)) < DARK)
        .count();
    assert!(
        (1..=3).contains(&dark),
        "edge line must be about 1-2 px wide, got {dark} dark pixels"
    );
}

// ---------- anti-aliasing ----------

/// Per column across a slanted screen line from model point `a` to `b`: the luminance
/// profile of the 13 pixels around the line, middle 60 % of the line only.
fn profiles(img: &Image, f: &Frame, a: [f64; 3], b: [f64; 3]) -> Vec<Vec<f64>> {
    let (pa, pb) = (f.px(uv(a)), f.px(uv(b)));
    let (lo, hi) = (pa.0.min(pb.0), pa.0.max(pb.0));
    let w = hi - lo;
    let mut out = Vec::new();
    for i in (lo + 0.2 * w) as u32..(hi - 0.2 * w) as u32 {
        let x = i as f64 + 0.5;
        let y = pa.1 + (x - pa.0) * (pb.1 - pa.1) / (pb.0 - pa.0);
        out.push(
            (-6..=6)
                .map(|k| lum(img.pixel(i, (y as i64 + k) as u32)))
                .collect(),
        );
    }
    out
}

/// Checks that between the darkest pixel of each profile and the far end in direction
/// `dir` (+1 down, −1 up) lies a pixel strictly between the two luminances, and that these
/// mixed values vary along the line (coverage changes along a slanted line).
fn assert_mixed(profiles: &[Vec<f64>], dir: i64, what: &str) {
    let mut rows_with_mix = 0;
    let mut values = std::collections::BTreeSet::new();
    for p in profiles {
        let (dk, &dark) = p
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(b.1))
            .unwrap();
        let far = if dir > 0 { p[p.len() - 1] } else { p[0] };
        let mut k = dk as i64 + dir;
        let mut found = false;
        while k >= 0 && (k as usize) < p.len() {
            let l = p[k as usize];
            if l > dark + 10.0 && l < far - 5.0 {
                found = true;
                values.insert(l.round() as i64);
            }
            k += dir;
        }
        if found {
            rows_with_mix += 1;
        }
    }
    assert!(
        profiles.len() > 20 && rows_with_mix * 10 >= profiles.len() * 8,
        "{what}: {rows_with_mix} of {} columns have a mixed pixel between line and far side",
        profiles.len()
    );
    assert!(
        values.len() >= 4,
        "{what}: mixed pixels must vary along the slanted line, got {values:?}"
    );
}

#[test]
fn borders_and_edge_lines_are_anti_aliased() {
    let img = iso(&the_box(), TOL);
    let f = box_frame();
    // Silhouette edge (0,0,0)-(30,0,0): −Y face above, background below.
    let p = profiles(&img, &f, [0.0, 0.0, 0.0], [30.0, 0.0, 0.0]);
    assert_mixed(&p, 1, "silhouette toward the background");
    // Edge line (0,0,20)-(30,0,20) between +Z (above) and −Y (below).
    let p = profiles(&img, &f, [0.0, 0.0, 20.0], [30.0, 0.0, 20.0]);
    assert_mixed(&p, 1, "edge line toward the −Y face");
    assert_mixed(&p, -1, "edge line toward the +Z face");
}

// ---------- determinism ----------

#[test]
fn same_part_gives_the_same_png_bytes() {
    let build = || {
        let s = K
            .difference(
                &the_box(),
                &K.translate(&K.make_cylinder(3.0, 40.0).unwrap(), [15.0, 5.0, -5.0])
                    .unwrap(),
            )
            .unwrap();
        let (m, e) = part(&s, TOL);
        encode_png(&render_part(&m, &e, Layout::FourView, 200).unwrap()).unwrap()
    };
    assert!(
        build() == build(),
        "the same part must give the same PNG bytes"
    );
}
