//! T024 acceptance checks: PNG preview (single view, four-view sheet, determinism, errors).
//!
//! Provenance of expected values: analytic. Every expected pixel position comes from the
//! documented projection and framing rule in `cad_kernel::preview` applied to the exact part
//! dimensions (written next to each check), never from a rendered image. PNG files are decoded
//! with the `png` crate decoder, independent of the rasterizer.

use std::path::PathBuf;

use cad_kernel::preview::{
    encode_png, render, write_png, Image, Layout, View, BACKGROUND, MAX_CELL_PX,
};
use cad_kernel::{Kernel, KernelError, Mesh, OcctKernel, OcctShape};

const K: OcctKernel = OcctKernel;
/// Mesh deflection, mm.
const TOL: f64 = 0.01;
/// Cell size, px.
const S: f64 = 200.0;
/// Width of the band around an analytic boundary where a pixel may go either way, px.
const BAND: f64 = 1.0;

fn mesh(shape: &OcctShape) -> Mesh {
    K.mesh(shape, TOL).unwrap()
}

/// Box 30 (X) × 10 (Y) × 20 (Z) at the origin.
fn box_30_10_20() -> Mesh {
    mesh(&K.make_box(30.0, 10.0, 20.0).unwrap())
}

/// Plate 40 × 40 × 5 with a through hole r = 8 at (20, 20).
fn holed_plate() -> OcctShape {
    let p = K.make_box(40.0, 40.0, 5.0).unwrap();
    let c = K
        .translate(&K.make_cylinder(8.0, 20.0).unwrap(), [20.0, 20.0, -5.0])
        .unwrap();
    K.difference(&p, &c).unwrap()
}

/// Asymmetric part, bbox [0,0,0]-[30,20,30]:
/// base box 30×20×10 without the corner x∈[20,30], y∈[10,20], plus a tower
/// x∈[0,10], y∈[0,5], z∈[0,30].
fn asymmetric() -> Mesh {
    let base = K.make_box(30.0, 20.0, 10.0).unwrap();
    let notch = K
        .translate(&K.make_box(20.0, 20.0, 20.0).unwrap(), [20.0, 10.0, -5.0])
        .unwrap();
    let tower = K.make_box(10.0, 5.0, 30.0).unwrap();
    mesh(
        &K.union(&K.difference(&base, &notch).unwrap(), &tower)
            .unwrap(),
    )
}

fn is_bg(img: &Image, x: u32, y: u32) -> bool {
    img.pixel(x, y) == BACKGROUND
}

/// Pixel rectangle `[x0, x1] × [y0, y1]` (image coordinates, y down) inside the cell whose
/// top-left pixel is `(ox, oy)`. Pixels whose center is inside the rectangle by more than
/// `BAND` must be part; pixels outside it by more than `BAND` must be background.
fn assert_rect(img: &Image, what: &str, (ox, oy): (u32, u32), r: [f64; 4]) {
    let [x0, x1, y0, y1] = r;
    let mut wrong = Vec::new();
    for j in 0..S as u32 {
        for i in 0..S as u32 {
            let (cx, cy) = (i as f64 + 0.5, j as f64 + 0.5);
            let inside = cx > x0 + BAND && cx < x1 - BAND && cy > y0 + BAND && cy < y1 - BAND;
            let outside = cx < x0 - BAND || cx > x1 + BAND || cy < y0 - BAND || cy > y1 + BAND;
            let bg = is_bg(img, ox + i, oy + j);
            if (inside && bg) || (outside && !bg) {
                wrong.push((i, j));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{what}: {} pixels disagree with the rectangle {r:?}, first {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(5)]
    );
}

/// Rectangle of a `w × h` (mm) silhouette at `scale` px/mm, centered in an `S` cell.
fn centered(w: f64, h: f64, scale: f64) -> [f64; 4] {
    let (pw, ph) = (w * scale, h * scale);
    [
        (S - pw) / 2.0,
        (S + pw) / 2.0,
        (S - ph) / 2.0,
        (S + ph) / 2.0,
    ]
}

// ---------- single view ----------

#[test]
fn front_view_of_a_box_fills_the_projected_rectangle() {
    // analytic: front shows X × Z = 30 × 20; scale = 0.8·200/30 = 16/3 px/mm →
    // 160 × 106.67 px centered: x 20..180, y 46.67..153.33.
    let img = render(&box_30_10_20(), Layout::Single(View::Front), S as u32).unwrap();
    assert_eq!((img.width, img.height), (200, 200));
    assert_eq!(img.rgb.len(), 3 * 200 * 200);
    assert_rect(&img, "front", (0, 0), centered(30.0, 20.0, 0.8 * S / 30.0));
}

#[test]
fn top_view_shows_a_through_hole_as_background() {
    // analytic: top shows X × Y = 40 × 40; scale = 0.8·200/40 = 4 px/mm → square 20..180.
    // Hole r = 8 mm at the center → circle r = 32 px around (100, 100).
    let img = render(&mesh(&holed_plate()), Layout::Single(View::Top), S as u32).unwrap();
    let (c, r) = (100.0, 32.0);
    let mut hole_px = 0;
    for j in 0..200u32 {
        for i in 0..200u32 {
            let (cx, cy) = (i as f64 + 0.5, j as f64 + 0.5);
            let d = ((cx - c).powi(2) + (cy - c).powi(2)).sqrt();
            let in_square = (20.0 + BAND..180.0 - BAND).contains(&cx)
                && (20.0 + BAND..180.0 - BAND).contains(&cy);
            if d < r - BAND {
                hole_px += 1;
                assert!(
                    is_bg(&img, i, j),
                    "pixel ({i},{j}) in the hole must be background"
                );
            } else if d > r + BAND && in_square {
                assert!(
                    !is_bg(&img, i, j),
                    "pixel ({i},{j}) on the plate must be part"
                );
            }
        }
    }
    assert!(
        hole_px > 3000,
        "the hole must cover about pi·31² px, got {hole_px}"
    );
}

/// Expected cover of one model point in a single view: view, (u, v) in model mm along screen
/// right / up, (u extent, v extent) of the view, part (true) or background, description.
type Case = (View, (f64, f64), (f64, f64), bool, &'static str);

/// Expected cover of model points in single views of the asymmetric part (bbox 30×20×30).
#[test]
fn single_views_have_the_documented_orientation() {
    let m = asymmetric();
    let cases: [Case; 9] = [
        // front: right = +X, up = +Z; extents 30 × 30.
        (
            View::Front,
            (5.0, 25.0),
            (30.0, 30.0),
            true,
            "tower top-left",
        ),
        (
            View::Front,
            (25.0, 25.0),
            (30.0, 30.0),
            false,
            "empty top-right",
        ),
        (
            View::Front,
            (25.0, 5.0),
            (30.0, 30.0),
            true,
            "base bottom-right",
        ),
        // top: right = +X, up = +Y; extents 30 × 20.
        (
            View::Top,
            (25.0, 15.0),
            (30.0, 20.0),
            false,
            "notch at +X +Y",
        ),
        (View::Top, (25.0, 5.0), (30.0, 20.0), true, "base at +X −Y"),
        (View::Top, (5.0, 15.0), (30.0, 20.0), true, "base at −X +Y"),
        // right: right = +Y, up = +Z; extents 20 × 30.
        (
            View::Right,
            (2.5, 25.0),
            (20.0, 30.0),
            true,
            "tower top-left",
        ),
        (
            View::Right,
            (15.0, 25.0),
            (20.0, 30.0),
            false,
            "empty top-right",
        ),
        (
            View::Right,
            (15.0, 5.0),
            (20.0, 30.0),
            true,
            "base bottom-right",
        ),
    ];
    for (view, (u, v), (w, h), part, what) in cases {
        let img = render(&m, Layout::Single(view), S as u32).unwrap();
        // analytic: scale = 0.8·S / max(w, h); bbox centered; v grows upward.
        let s = 0.8 * S / w.max(h);
        let x = (S - w * s) / 2.0 + u * s;
        let y = (S - h * s) / 2.0 + (h - v) * s;
        assert_eq!(
            !is_bg(&img, x as u32, y as u32),
            part,
            "{view:?} {what}: model ({u}, {v}) → pixel ({x:.1}, {y:.1}) must be {}",
            if part { "part" } else { "background" }
        );
    }
}

// ---------- four-view sheet ----------

#[test]
fn four_view_sheet_places_views_third_angle_with_shared_scale() {
    // analytic: sheet 400 × 400; cells top (0,0), iso (200,0), front (0,200), right (200,200).
    // Orthographic views share scale = 0.8·200 / max(30, 10, 20) = 16/3 px/mm.
    let img = render(&box_30_10_20(), Layout::FourView, S as u32).unwrap();
    assert_eq!((img.width, img.height), (400, 400));
    let s = 0.8 * S / 30.0;
    assert_rect(&img, "top (X × Y)", (0, 0), centered(30.0, 10.0, s));
    assert_rect(&img, "front (X × Z)", (0, 200), centered(30.0, 20.0, s));
    assert_rect(&img, "right (Y × Z)", (200, 200), centered(10.0, 20.0, s));
    // iso: drawn, and inside the 10 % margin of its own cell.
    let mut part = 0;
    for j in 0..200u32 {
        for i in 0..200u32 {
            if !is_bg(&img, 200 + i, j) {
                part += 1;
                let margin = 0.1 * S - BAND;
                let (cx, cy) = (i as f64 + 0.5, j as f64 + 0.5);
                assert!(
                    cx > margin && cx < S - margin && cy > margin && cy < S - margin,
                    "iso pixel ({i},{j}) is outside the 10 % margin"
                );
            }
        }
    }
    assert!(part > 5000, "iso view must show the part, got {part} px");
}

// ---------- PNG and determinism ----------

fn decode(bytes: &[u8]) -> Image {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .expect("valid PNG");
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).expect("PNG frame");
    assert_eq!(info.color_type, png::ColorType::Rgb, "8-bit RGB PNG");
    assert_eq!(info.bit_depth, png::BitDepth::Eight, "8-bit RGB PNG");
    buf.truncate(info.buffer_size());
    Image {
        width: info.width,
        height: info.height,
        rgb: buf,
    }
}

#[test]
fn png_round_trips_and_is_deterministic() {
    // Two independent builds and meshes of the same model.
    let a = render(&mesh(&holed_plate()), Layout::FourView, 160).unwrap();
    let b = render(&mesh(&holed_plate()), Layout::FourView, 160).unwrap();
    let pa = encode_png(&a).unwrap();
    let pb = encode_png(&b).unwrap();
    assert_eq!(&pa[..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    assert!(pa == pb, "the same model must give the same PNG bytes");
    assert_eq!(decode(&pa), a, "decoded PNG must equal the rendered image");

    let dir = std::env::temp_dir().join(format!("cadai-t024-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("plate.png");
    write_png(&mesh(&holed_plate()), Layout::FourView, 160, &path).unwrap();
    assert!(
        std::fs::read(&path).unwrap() == pa,
        "write_png must write the same bytes as encode_png(render(..))"
    );
}

// ---------- errors ----------

fn assert_err_words(r: Result<impl std::fmt::Debug, KernelError>, what: &str, words: &[&str]) {
    let text = r.expect_err(what).to_string();
    for w in words {
        assert!(
            text.contains(w),
            "{what}: error must contain {w:?}, got: {text}"
        );
    }
}

#[test]
fn invalid_input_gives_clear_errors() {
    let m = box_30_10_20();
    assert_err_words(
        render(&Mesh::default(), Layout::FourView, 200),
        "empty mesh",
        &["no triangles"],
    );
    assert_err_words(render(&m, Layout::FourView, 0), "cell 0", &["cell", "0"]);
    assert_err_words(
        render(&m, Layout::FourView, MAX_CELL_PX + 1),
        "cell too large",
        &["cell", "4096"],
    );
    let bad = Mesh {
        positions: vec![[0.0; 3], [1.0, 0.0, 0.0]],
        triangles: vec![[0, 1, 2]],
    };
    assert_err_words(
        render(&bad, Layout::FourView, 200),
        "bad index",
        &["beyond"],
    );
    let missing: PathBuf = std::env::temp_dir()
        .join(format!("cadai-t024-missing-{}", std::process::id()))
        .join("no-such-dir")
        .join("p.png");
    assert_err_words(
        write_png(&m, Layout::FourView, 100, &missing),
        "missing dir",
        &["does not exist"],
    );
    assert_err_words(
        write_png(&m, Layout::FourView, 100, &std::env::temp_dir()),
        "directory",
        &["is a directory"],
    );
}

#[test]
fn flat_mesh_renders_without_panic() {
    // A single triangle in the XY plane: zero extent along Z, seen edge-on from the front.
    let flat = Mesh {
        positions: vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0], [0.0, 10.0, 0.0]],
        triangles: vec![[0, 1, 2]],
    };
    for layout in [
        Layout::Single(View::Front),
        Layout::Single(View::Top),
        Layout::Single(View::Iso),
        Layout::FourView,
    ] {
        let img = render(&flat, layout, 64).unwrap();
        assert_eq!(img.rgb.len(), 3 * (img.width * img.height) as usize);
    }
}

// ---------- review checks ----------

#[test]
fn open_quad_has_no_pinholes_on_its_diagonal() {
    // A 30 × 20 quad in the XZ plane, two triangles sharing the diagonal; one layer, so no
    // back face hides a gap. analytic: front view fills the same rectangle as a 30 × 20 box,
    // scale = 0.8·S / 30, at any cell size.
    let quad = Mesh {
        positions: vec![
            [0.0, 0.0, 0.0],
            [30.0, 0.0, 0.0],
            [30.0, 0.0, 20.0],
            [0.0, 0.0, 20.0],
        ],
        triangles: vec![[0, 1, 2], [0, 2, 3]],
    };
    for cell in 50..120u32 {
        let img = render(&quad, Layout::Single(View::Front), cell).unwrap();
        let c = cell as f64;
        let s = 0.8 * c / 30.0;
        let (x0, x1) = ((c - 30.0 * s) / 2.0, (c + 30.0 * s) / 2.0);
        let (y0, y1) = ((c - 20.0 * s) / 2.0, (c + 20.0 * s) / 2.0);
        for j in 0..cell {
            for i in 0..cell {
                let (cx, cy) = (i as f64 + 0.5, j as f64 + 0.5);
                if cx > x0 + BAND && cx < x1 - BAND && cy > y0 + BAND && cy < y1 - BAND {
                    assert!(
                        !is_bg(&img, i, j),
                        "cell {cell}: pixel ({i},{j}) inside the quad is background"
                    );
                }
            }
        }
    }
}

#[test]
fn iso_view_is_seen_from_front_right_top() {
    // analytic: iso eye (1,−1,1)/√3, screen right = (1,1,0)/√2, up = (−1,1,2)/√6.
    // Asymmetric part: u = (x+y)/√2 spans [0, 40/√2]; v = (−x+y+2z)/√6 spans
    // [−30/√6 (at (30,0,0)), 65/√6 (tower top corner (0,5,30))].
    let img = render(&asymmetric(), Layout::Single(View::Iso), S as u32).unwrap();
    let (r2, r6) = (2f64.sqrt(), 6f64.sqrt());
    let (u_lo, u_hi, v_lo, v_hi) = (0.0, 40.0 / r2, -30.0 / r6, 65.0 / r6);
    let s = 0.8 * S / (u_hi - u_lo).max(v_hi - v_lo);
    let px = |u: f64, v: f64| {
        let x = (S - (u_hi - u_lo) * s) / 2.0 + (u - u_lo) * s;
        let y = (S - (v_hi - v_lo) * s) / 2.0 + (v_hi - v) * s;
        (x as u32, y as u32)
    };
    // Tower top center (5, 2.5, 30): visible, upper left.
    let (x, y) = px(7.5 / r2, 57.5 / r6);
    assert!(!is_bg(&img, x, y), "tower top at ({x},{y}) must be part");
    // u = 25, v = 20 needs x+y ≈ 35 and z ≈ 32 > every height there: empty, upper right.
    let (x, y) = px(25.0, 20.0);
    assert!(
        is_bg(&img, x, y),
        "upper right ({x},{y}) must be background"
    );
}

#[test]
fn four_view_sheet_is_limited_to_4096_px() {
    // 2·cell ≤ 4096 keeps a sheet's RGB + depth buffers far below 1 GB.
    let m = box_30_10_20();
    assert_err_words(
        render(&m, Layout::FourView, 2049),
        "sheet too large",
        &["2048"],
    );
    let img = render(&m, Layout::Single(View::Front), 2049).unwrap();
    assert_eq!(img.width, 2049);
}
