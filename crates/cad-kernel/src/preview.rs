//! PNG preview of a mesh: software z-buffer raster, no GPU, no window.
//!
//! Views are orthographic (build123d/FreeCAD names):
//! - front: seen from −Y; screen right = +X, screen up = +Z.
//! - top: seen from +Z; right = +X, up = +Y.
//! - right: seen from +X; right = +Y, up = +Z.
//! - iso: seen from (1, −1, 1); up = +Z projected onto the screen.
//!
//! Framing: a single view scales the projected bounding box to 80 % of the cell
//! (`0.8 · cell / max(width, height)`) and centers it. The four-view sheet is a 2×2 grid,
//! third-angle: `top | iso` over `front | right`. Its three orthographic views share the scale
//! `0.8 · cell / max(dx, dy, dz)` so sizes compare across views; iso fits its own extent.
//!
//! Look: a neutral grey material with a key light and a fill light over ambient, shaded per
//! mesh point and interpolated (smooth on curved faces, sharp at creases). Dark lines show the
//! edges and the silhouette. Each pixel averages `ss × ss` samples (`ss` = 3 up to a 1024 px
//! cell, fewer above); a sample belongs to a triangle when its center is inside it. Background
//! is pure white; part pixels are never pure white. Views of a sheet render in parallel, each
//! into its own buffers, so the output is deterministic.

use std::collections::HashMap;
use std::path::Path;

use crate::export::write_file;
use crate::{writable_path, KernelError, Mesh};

/// Largest image side in pixels: the cell limit of a single view; a four-view cell is at
/// most half of it.
pub const MAX_CELL_PX: u32 = 4096;

/// Background color of every preview.
pub const BACKGROUND: [u8; 3] = [255, 255, 255];

/// One orthographic view direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Front,
    Top,
    Right,
    Iso,
}

/// What the image shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    /// One view in a `cell × cell` image.
    Single(View),
    /// Front, top, right and iso in a `2·cell × 2·cell` image.
    FourView,
}

/// An RGB image, rows top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    /// `3 · width · height` bytes, RGB, row-major from the top-left pixel.
    pub rgb: Vec<u8>,
}

impl Image {
    /// Color of pixel `(x, y)`, `y` counted from the top.
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 3] {
        let i = 3 * (y as usize * self.width as usize + x as usize);
        [self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]]
    }
}

/// Renders `mesh` with `layout`; every view cell is `cell_px × cell_px` pixels. Lines show
/// the mesh creases sharper than 30°, its open borders and the silhouette.
pub fn render(mesh: &Mesh, layout: Layout, cell_px: u32) -> Result<Image, KernelError> {
    let op = format!("render({layout:?}, cell {cell_px} px)");
    check_input(&op, mesh, &[], layout, cell_px)?;
    let lines: Vec<Vec<[f64; 3]>> = feature_edges(mesh)
        .into_iter()
        .map(|[a, b]| vec![mesh.positions[a], mesh.positions[b]])
        .collect();
    Ok(draw_layout(mesh, &lines, layout, cell_px as usize))
}

/// Renders `mesh` with the B-rep edge polylines `edges` (from `Kernel::edge_lines`) drawn as
/// lines, plus the silhouette; every view cell is `cell_px × cell_px` pixels.
pub fn render_part(
    mesh: &Mesh,
    edges: &[Vec<[f64; 3]>],
    layout: Layout,
    cell_px: u32,
) -> Result<Image, KernelError> {
    let op = format!("render_part({layout:?}, cell {cell_px} px)");
    check_input(&op, mesh, edges, layout, cell_px)?;
    Ok(draw_layout(mesh, edges, layout, cell_px as usize))
}

/// Encodes `image` as an 8-bit RGB PNG. The same image gives the same bytes.
pub fn encode_png(image: &Image) -> Result<Vec<u8>, KernelError> {
    let err = |e: png::EncodingError| KernelError {
        op: format!("encode_png({}×{})", image.width, image.height),
        message: format!("PNG encoding failed: {e}."),
    };
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, image.width, image.height);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Balanced);
    let mut writer = enc.write_header().map_err(err)?;
    writer.write_image_data(&image.rgb).map_err(err)?;
    writer.finish().map_err(err)?;
    Ok(out)
}

/// Renders `mesh` and writes the PNG to `path`. A missing parent directory is an error.
pub fn write_png(
    mesh: &Mesh,
    layout: Layout,
    cell_px: u32,
    path: &Path,
) -> Result<(), KernelError> {
    let op = format!("write_png({})", path.display());
    writable_path(&op, path)?;
    let png = encode_png(&render(mesh, layout, cell_px)?)?;
    write_file(&op, path, &png)
}

/// Renders `mesh` with its B-rep edge polylines `edges` (see [`render_part`]) and writes the
/// PNG to `path`. A missing parent directory is an error.
pub fn write_part_png(
    mesh: &Mesh,
    edges: &[Vec<[f64; 3]>],
    layout: Layout,
    cell_px: u32,
    path: &Path,
) -> Result<(), KernelError> {
    let op = format!("write_png({})", path.display());
    writable_path(&op, path)?;
    let png = encode_png(&render_part(mesh, edges, layout, cell_px)?)?;
    write_file(&op, path, &png)
}

/// Neutral light grey material, before shading. Shading scales it by at most 1, so a part
/// pixel is never white.
const PART: [f64; 3] = [208.0, 211.0, 216.0];
/// Edge and silhouette line color.
const EDGE: [u8; 3] = [32, 35, 40];
/// Shade = PART · (AMBIENT + KEY · max(0, n·L_key) + FILL · max(0, n·L_fill)); the weights
/// sum to 1. Each term changes by at most its weight per radian of normal rotation.
const AMBIENT: f64 = 0.5;
const KEY: f64 = 0.4;
const FILL: f64 = 0.1;
/// Dihedral angle above which a shared mesh edge is a crease: `render` draws it as a line,
/// and shading does not average normals across it. Degrees.
const CREASE_DEG: f64 = 30.0;
/// Line reach from its center line, in pixels: over part samples and over background samples.
/// The part reach is wider than a third of a pixel, so an outline always has a fully dark
/// pixel; the background reach keeps the outline leak below one pixel.
const REACH_PART: f64 = 1.0;
const REACH_BACKGROUND: f64 = 0.35;
/// Samples per pixel side: 3, or fewer when the cell is larger than this many samples / 3.
const MAX_SAMPLE_SIDE: usize = 3072;

fn check_input(
    op: &str,
    mesh: &Mesh,
    edges: &[Vec<[f64; 3]>],
    layout: Layout,
    cell_px: u32,
) -> Result<(), KernelError> {
    let fail = |message: String| {
        Err(KernelError {
            op: op.into(),
            message,
        })
    };
    // The image side is at most MAX_CELL_PX, so RGB + depth buffers stay well below 1 GB.
    let max = match layout {
        Layout::Single(_) => MAX_CELL_PX,
        Layout::FourView => MAX_CELL_PX / 2,
    };
    if cell_px == 0 || cell_px > max {
        return fail(format!(
            "cell size {cell_px} px is not valid; give a view cell size from 1 to {max} px \
             for {layout:?} (the image side is at most {MAX_CELL_PX} px), e.g. 512."
        ));
    }
    if mesh.triangles.is_empty() {
        return fail(
            "the mesh has no triangles; there is nothing to draw. Mesh a solid part.".into(),
        );
    }
    if let Some(t) = mesh
        .triangles
        .iter()
        .find(|t| t.iter().any(|&i| i as usize >= mesh.positions.len()))
    {
        return fail(format!(
            "triangle {t:?} refers to a point beyond the {} mesh points.",
            mesh.positions.len()
        ));
    }
    if let Some(p) = mesh
        .positions
        .iter()
        .chain(edges.iter().flatten())
        .find(|p| p.iter().any(|c| !c.is_finite()))
    {
        return fail(format!(
            "mesh or edge point {p:?} is not finite. Re-mesh the part."
        ));
    }
    Ok(())
}

/// Scale (px per model unit) that fits `extent` into 80 % of the cell.
fn fit_scale(cell: usize, extent: f64) -> f64 {
    if extent > 0.0 {
        0.8 * cell as f64 / extent
    } else {
        1.0
    }
}

/// Bounds of `f(p)` over the mesh points used by triangles.
fn bounds(mesh: &Mesh, f: impl Fn([f64; 3]) -> [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for &i in mesh.triangles.iter().flatten() {
        let q = f(mesh.positions[i as usize]);
        for k in 0..3 {
            lo[k] = lo[k].min(q[k]);
            hi[k] = hi[k].max(q[k]);
        }
    }
    (lo, hi)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn unit(a: [f64; 3]) -> Option<[f64; 3]> {
    let len = dot(a, a).sqrt();
    (len > 0.0).then(|| a.map(|x| x / len))
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Orthographic camera: screen axes and the direction toward the eye (larger depth = nearer).
struct Camera {
    right: [f64; 3],
    up: [f64; 3],
    eye: [f64; 3],
}

impl Camera {
    fn of(view: View) -> Camera {
        let (right, up, eye) = match view {
            View::Front => ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]),
            View::Top => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            View::Right => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            View::Iso => {
                let s3 = 1.0 / 3f64.sqrt();
                let s2 = 1.0 / 2f64.sqrt();
                let s6 = 1.0 / 6f64.sqrt();
                // right = Z × eye, up = eye × right.
                ([s2, s2, 0.0], [-s6, s6, 2.0 * s6], [s3, -s3, s3])
            }
        };
        Camera { right, up, eye }
    }

    /// (screen u, screen v, depth) of a model point.
    fn project(&self, p: [f64; 3]) -> [f64; 3] {
        [dot(p, self.right), dot(p, self.up), dot(p, self.eye)]
    }

    /// Largest projected extent of the mesh on the screen.
    fn extent(&self, mesh: &Mesh) -> f64 {
        let (lo, hi) = bounds(mesh, |p| self.project(p));
        (hi[0] - lo[0]).max(hi[1] - lo[1])
    }

    /// Direction toward a light at `eye + a·up + b·right`.
    fn light(&self, a: f64, b: f64) -> [f64; 3] {
        let l = [0, 1, 2].map(|i| self.eye[i] + a * self.up[i] + b * self.right[i]);
        unit(l).unwrap_or(self.eye)
    }

    /// Color of a surface point with unit normal `n`: key light from the upper left, fill
    /// light from the lower right, both near the eye.
    fn shade(&self, n: [f64; 3]) -> [f64; 3] {
        let key = dot(n, self.light(0.5, -0.3)).max(0.0);
        let fill = dot(n, self.light(-0.3, 0.6)).max(0.0);
        let k = AMBIENT + KEY * key + FILL * fill;
        PART.map(|c| c * k)
    }
}

/// Representative point index per mesh point: points at the same position (to 1e-7 of the
/// part size) share the smallest index.
fn weld(mesh: &Mesh) -> Vec<usize> {
    let (lo, hi) = bounds(mesh, |p| p);
    let size = (0..3).map(|i| hi[i] - lo[i]).fold(0.0, f64::max);
    let q = if size > 0.0 { size * 1e-7 } else { 1.0 };
    let key = |p: [f64; 3]| p.map(|c| (c / q).round() as i64);
    let mut first: HashMap<[i64; 3], usize> = HashMap::new();
    mesh.positions
        .iter()
        .enumerate()
        .map(|(i, &p)| *first.entry(key(p)).or_insert(i))
        .collect()
}

/// Welded mesh edges and the triangles on each, sorted by edge.
fn edge_sides(mesh: &Mesh, ids: &[usize]) -> Vec<([usize; 2], Vec<usize>)> {
    let mut sides: HashMap<[usize; 2], Vec<usize>> = HashMap::new();
    for (ti, t) in mesh.triangles.iter().enumerate() {
        let [a, b, c] = t.map(|i| ids[i as usize]);
        for (u, v) in [(a, b), (b, c), (c, a)] {
            if u != v {
                sides.entry([u.min(v), u.max(v)]).or_default().push(ti);
            }
        }
    }
    let mut out: Vec<_> = sides.into_iter().collect();
    out.sort_unstable_by_key(|(e, _)| *e);
    out
}

fn face_normal(mesh: &Mesh, t: [u32; 3]) -> Option<[f64; 3]> {
    let [pa, pb, pc] = t.map(|i| mesh.positions[i as usize]);
    unit(cross(sub(pb, pa), sub(pc, pa)))
}

/// Mesh edges to draw as lines: open boundaries and creases sharper than `CREASE_DEG`.
/// Points are welded by position, so face borders of a per-face triangulation are shared
/// edges and smooth seams (cylinder seams, tangent fillets) are not drawn.
fn feature_edges(mesh: &Mesh) -> Vec<[usize; 2]> {
    let ids = weld(mesh);
    let cos_crease = CREASE_DEG.to_radians().cos();
    edge_sides(mesh, &ids)
        .into_iter()
        .filter(|(_, ts)| match ts.as_slice() {
            [t1, t2] => match (
                face_normal(mesh, mesh.triangles[*t1]),
                face_normal(mesh, mesh.triangles[*t2]),
            ) {
                (Some(n1), Some(n2)) => dot(n1, n2) < cos_crease,
                _ => false,
            },
            _ => true,
        })
        .map(|(e, _)| e)
        .collect()
}

/// View-independent data of a mesh: unit normals per triangle and per triangle corner, and
/// the welded edges with two triangles (silhouette candidates).
struct Scene<'a> {
    mesh: &'a Mesh,
    lines: &'a [Vec<[f64; 3]>],
    normals: Vec<Option<[f64; 3]>>,
    corners: Vec<[[f64; 3]; 3]>,
    pairs: Vec<([usize; 2], [usize; 2])>,
}

impl<'a> Scene<'a> {
    fn new(mesh: &'a Mesh, lines: &'a [Vec<[f64; 3]>]) -> Scene<'a> {
        let ids = weld(mesh);
        let normals: Vec<Option<[f64; 3]>> = mesh
            .triangles
            .iter()
            .map(|&t| face_normal(mesh, t))
            .collect();
        // Area-weighted normals of the triangles at each welded point.
        let mut around: Vec<Vec<usize>> = vec![Vec::new(); mesh.positions.len()];
        for (ti, t) in mesh.triangles.iter().enumerate() {
            for &i in t {
                around[ids[i as usize]].push(ti);
            }
        }
        let area_normal = |t: [u32; 3]| {
            let [pa, pb, pc] = t.map(|i| mesh.positions[i as usize]);
            cross(sub(pb, pa), sub(pc, pa))
        };
        let cos_crease = CREASE_DEG.to_radians().cos();
        // A corner averages the triangles at its point that are within CREASE_DEG of its own
        // triangle, so curved faces shade smoothly and creases stay sharp.
        let corners = mesh
            .triangles
            .iter()
            .zip(&normals)
            .map(|(t, n)| {
                let Some(n) = *n else {
                    return [[0.0; 3]; 3];
                };
                t.map(|i| {
                    let mut sum = [0.0; 3];
                    for &o in &around[ids[i as usize]] {
                        if normals[o].is_some_and(|m| dot(m, n) >= cos_crease) {
                            let a = area_normal(mesh.triangles[o]);
                            sum = [0, 1, 2].map(|k| sum[k] + a[k]);
                        }
                    }
                    unit(sum).unwrap_or(n)
                })
            })
            .collect();
        let pairs = edge_sides(mesh, &ids)
            .into_iter()
            .filter_map(|(e, ts)| match ts.as_slice() {
                [t1, t2] => Some((e, [*t1, *t2])),
                _ => None,
            })
            .collect();
        Scene {
            mesh,
            lines,
            normals,
            corners,
            pairs,
        }
    }

    /// RGB bytes of one `cell × cell` view.
    fn view(&self, cam: &Camera, scale: f64, cell: usize) -> Vec<u8> {
        let mesh = self.mesh;
        let ss = (MAX_SAMPLE_SIDE / cell).clamp(1, 3);
        let mut buf = Samples::new(cell * ss);
        let k = ss as f64;
        let (lo, hi) = bounds(mesh, |p| cam.project(p));
        let c = cell as f64;
        let x0 = (c - (hi[0] - lo[0]) * scale) / 2.0;
        let y0 = (c - (hi[1] - lo[1]) * scale) / 2.0;
        // Sample coordinates (x right, y down) and depth, all in sample units.
        let screen = |p: [f64; 3]| {
            let [u, v, d] = cam.project(p);
            [
                k * (x0 + (u - lo[0]) * scale),
                k * (y0 + (hi[1] - v) * scale),
                k * scale * d,
            ]
        };

        let front = |ti: usize| self.normals[ti].map(|n| dot(n, cam.eye) > 1e-12);
        for (ti, t) in mesh.triangles.iter().enumerate() {
            let Some(facing) = front(ti) else {
                continue;
            };
            // A back face (open mesh, or hidden) is lit as if seen from its other side.
            let s = if facing { 1.0 } else { -1.0 };
            let colors = self.corners[ti].map(|n| cam.shade(n.map(|x| s * x)));
            let v = t.map(|i| screen(mesh.positions[i as usize]));
            buf.triangle(v, colors);
        }

        // Lines are hidden only where a surface lies in front of them all around: the depth
        // test uses the farthest depth of the 3 × 3 samples at the line point, so a
        // silhouette next to the background is never hidden by the surface it bounds.
        let near = buf.farthest_around();
        let slack = 2.0 * k;
        for line in self.lines {
            for w in line.windows(2) {
                buf.line(screen(w[0]), screen(w[1]), k, slack, &near);
            }
        }
        for &([a, b], [t1, t2]) in &self.pairs {
            if front(t1).is_some() && front(t2).is_some() && front(t1) != front(t2) {
                let (pa, pb) = (mesh.positions[a], mesh.positions[b]);
                buf.line(screen(pa), screen(pb), k, slack, &near);
            }
        }
        buf.downsample(ss)
    }
}

/// Renders every view of `layout` and places them in the image.
fn draw_layout(mesh: &Mesh, lines: &[Vec<[f64; 3]>], layout: Layout, cell: usize) -> Image {
    let scene = Scene::new(mesh, lines);
    let fit = |view: View| fit_scale(cell, Camera::of(view).extent(mesh));
    let views: Vec<(View, (usize, usize), f64)> = match layout {
        Layout::Single(view) => vec![(view, (0, 0), fit(view))],
        Layout::FourView => {
            let (lo, hi) = bounds(mesh, |p| p);
            let ortho = fit_scale(cell, (0..3).map(|i| hi[i] - lo[i]).fold(0.0, f64::max));
            vec![
                (View::Top, (0, 0), ortho),
                (View::Iso, (cell, 0), fit(View::Iso)),
                (View::Front, (0, cell), ortho),
                (View::Right, (cell, cell), ortho),
            ]
        }
    };
    let side = match layout {
        Layout::Single(_) => cell,
        Layout::FourView => 2 * cell,
    };
    let cells: Vec<Vec<u8>> = std::thread::scope(|s| {
        let scene = &scene;
        let jobs: Vec<_> = views
            .iter()
            .map(|&(view, _, scale)| s.spawn(move || scene.view(&Camera::of(view), scale, cell)))
            .collect();
        jobs.into_iter()
            .map(|j| j.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
            .collect()
    });
    let mut rgb = vec![0u8; 3 * side * side];
    for ((_, (ox, oy), _), px) in views.iter().zip(&cells) {
        for y in 0..cell {
            let dst = 3 * ((oy + y) * side + ox);
            rgb[dst..dst + 3 * cell].copy_from_slice(&px[3 * y * cell..3 * (y + 1) * cell]);
        }
    }
    Image {
        width: side as u32,
        height: side as u32,
        rgb,
    }
}

/// Square sample buffer of one view: color and depth per sample.
struct Samples {
    side: usize,
    rgb: Vec<[u8; 3]>,
    depth: Vec<f64>,
}

impl Samples {
    fn new(side: usize) -> Samples {
        Samples {
            side,
            rgb: vec![BACKGROUND; side * side],
            depth: vec![f64::NEG_INFINITY; side * side],
        }
    }

    /// Fills the samples whose centers lie inside the screen triangle `v` with depth test;
    /// the color interpolates the corner colors.
    fn triangle(&mut self, v: [[f64; 3]; 3], colors: [[f64; 3]; 3]) {
        // Evaluated with the endpoints in a fixed order, so two triangles sharing an edge get
        // exactly opposite values and a sample center on that edge is inside at least one.
        let edge = |a: [f64; 3], b: [f64; 3], p: [f64; 2]| {
            let f = |a: [f64; 3], b: [f64; 3]| {
                (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
            };
            if (a[0], a[1]) <= (b[0], b[1]) {
                f(a, b)
            } else {
                -f(b, a)
            }
        };
        let area = edge(v[0], v[1], [v[2][0], v[2][1]]);
        if area == 0.0 || !area.is_finite() {
            return;
        }
        let last = self.side as f64 - 1.0;
        let min = |k: usize| v[0][k].min(v[1][k]).min(v[2][k]);
        let max = |k: usize| v[0][k].max(v[1][k]).max(v[2][k]);
        let (i0, i1) = (
            (min(0) - 0.5).ceil().max(0.0),
            (max(0) - 0.5).floor().min(last),
        );
        let (j0, j1) = (
            (min(1) - 0.5).ceil().max(0.0),
            (max(1) - 0.5).floor().min(last),
        );
        if i0 > i1 || j0 > j1 {
            return;
        }
        for j in j0 as usize..=j1 as usize {
            for i in i0 as usize..=i1 as usize {
                let p = [i as f64 + 0.5, j as f64 + 0.5];
                let w = [
                    edge(v[1], v[2], p),
                    edge(v[2], v[0], p),
                    edge(v[0], v[1], p),
                ];
                let inside = if area > 0.0 {
                    w.iter().all(|&x| x >= 0.0)
                } else {
                    w.iter().all(|&x| x <= 0.0)
                };
                if !inside {
                    continue;
                }
                let b = w.map(|x| x / area);
                let d = b[0] * v[0][2] + b[1] * v[1][2] + b[2] * v[2][2];
                let idx = j * self.side + i;
                if d > self.depth[idx] {
                    self.depth[idx] = d;
                    self.rgb[idx] = [0, 1, 2].map(|ch| {
                        let x = b[0] * colors[0][ch] + b[1] * colors[1][ch] + b[2] * colors[2][ch];
                        x.round().clamp(0.0, 254.0) as u8
                    });
                }
            }
        }
    }

    /// The farthest depth of the 3 × 3 samples around each sample (background: −∞).
    fn farthest_around(&self) -> Vec<f64> {
        let n = self.side;
        let mut rows = vec![f64::NEG_INFINITY; n * n];
        for j in 0..n {
            for i in 0..n {
                let lo = i.saturating_sub(1);
                let hi = (i + 1).min(n - 1);
                rows[j * n + i] = (lo..=hi)
                    .map(|x| self.depth[j * n + x])
                    .fold(f64::INFINITY, f64::min);
            }
        }
        let mut out = vec![f64::NEG_INFINITY; n * n];
        for j in 0..n {
            let lo = j.saturating_sub(1);
            let hi = (j + 1).min(n - 1);
            for i in 0..n {
                out[j * n + i] = (lo..=hi)
                    .map(|y| rows[y * n + i])
                    .fold(f64::INFINITY, f64::min);
            }
        }
        out
    }

    /// Draws the segment `a`–`b` (sample coordinates and depth) as a line of `px` samples per
    /// pixel: over part samples up to `REACH_PART` pixels from its center line, over
    /// background up to `REACH_BACKGROUND`. A line point is hidden when the depth in `near`
    /// at it is more than `slack` in front of it.
    fn line(&mut self, a: [f64; 3], b: [f64; 3], px: f64, slack: f64, near: &[f64]) {
        let n = self.side;
        let reach = REACH_PART * px;
        let last = n as f64 - 1.0;
        let (i0, i1) = (
            (a[0].min(b[0]) - reach - 0.5).ceil().max(0.0),
            (a[0].max(b[0]) + reach - 0.5).floor().min(last),
        );
        let (j0, j1) = (
            (a[1].min(b[1]) - reach - 0.5).ceil().max(0.0),
            (a[1].max(b[1]) + reach - 0.5).floor().min(last),
        );
        if !(i0 <= i1 && j0 <= j1) {
            return;
        }
        let d = [b[0] - a[0], b[1] - a[1]];
        let len2 = d[0] * d[0] + d[1] * d[1];
        let (r_part, r_bg) = ((REACH_PART * px).powi(2), (REACH_BACKGROUND * px).powi(2));
        for j in j0 as usize..=j1 as usize {
            for i in i0 as usize..=i1 as usize {
                let p = [i as f64 + 0.5, j as f64 + 0.5];
                let t = if len2 > 0.0 {
                    (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let q = [a[0] + t * d[0], a[1] + t * d[1]];
                let dist2 = (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2);
                let idx = j * n + i;
                let r2 = if self.depth[idx] > f64::NEG_INFINITY {
                    r_part
                } else {
                    r_bg
                };
                if dist2 > r2 {
                    continue;
                }
                let (qi, qj) = (
                    q[0].floor().clamp(0.0, last) as usize,
                    q[1].floor().clamp(0.0, last) as usize,
                );
                let dq = a[2] + t * (b[2] - a[2]);
                if dq + slack >= near[qj * n + qi] {
                    self.rgb[idx] = EDGE;
                }
            }
        }
    }

    /// RGB bytes of the `side / ss` pixel image: each pixel is the mean of its samples.
    fn downsample(&self, ss: usize) -> Vec<u8> {
        let cell = self.side / ss;
        let count = (ss * ss) as u32;
        let mut out = Vec::with_capacity(3 * cell * cell);
        for y in 0..cell {
            for x in 0..cell {
                let mut sum = [0u32; 3];
                for sy in 0..ss {
                    for sx in 0..ss {
                        let s = self.rgb[(y * ss + sy) * self.side + x * ss + sx];
                        for ch in 0..3 {
                            sum[ch] += s[ch] as u32;
                        }
                    }
                }
                out.extend(sum.map(|v| ((v + count / 2) / count) as u8));
            }
        }
        out
    }
}
