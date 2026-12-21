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
//! A pixel belongs to a triangle when the pixel center is inside it. Background is pure white;
//! part pixels are never pure white.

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

/// Renders `mesh` with `layout`; every view cell is `cell_px × cell_px` pixels.
pub fn render(mesh: &Mesh, layout: Layout, cell_px: u32) -> Result<Image, KernelError> {
    let op = format!("render({layout:?}, cell {cell_px} px)");
    check_input(&op, mesh, layout, cell_px)?;
    let cell = cell_px as usize;
    let edges = feature_edges(mesh);
    match layout {
        Layout::Single(view) => {
            let mut canvas = Canvas::new(cell, cell);
            let cam = Camera::of(view);
            let scale = fit_scale(cell, cam.extent(mesh));
            canvas.draw(mesh, &edges, &cam, scale, (0, 0), cell);
            Ok(canvas.into_image())
        }
        Layout::FourView => {
            let mut canvas = Canvas::new(2 * cell, 2 * cell);
            let (lo, hi) = bounds(mesh, |p| p);
            let ortho = fit_scale(cell, (0..3).map(|i| hi[i] - lo[i]).fold(0.0, f64::max));
            for (view, origin) in [
                (View::Top, (0, 0)),
                (View::Iso, (cell, 0)),
                (View::Front, (0, cell)),
                (View::Right, (cell, cell)),
            ] {
                let cam = Camera::of(view);
                let scale = if view == View::Iso {
                    fit_scale(cell, cam.extent(mesh))
                } else {
                    ortho
                };
                canvas.draw(mesh, &edges, &cam, scale, origin, cell);
            }
            Ok(canvas.into_image())
        }
    }
}

/// Renders `mesh` with the B-rep edge polylines `edges` (from `Kernel::edge_lines`) drawn as
/// lines; every view cell is `cell_px × cell_px` pixels.
pub fn render_part(
    _mesh: &Mesh,
    _edges: &[Vec<[f64; 3]>],
    _layout: Layout,
    _cell_px: u32,
) -> Result<Image, KernelError> {
    todo!()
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

/// Part color before shading; shading only darkens it, so a part pixel is never white.
const PART: [f64; 3] = [150.0, 180.0, 215.0];
/// Feature edge color.
const EDGE: [u8; 3] = [40, 45, 60];
/// Dihedral angle above which a shared mesh edge is drawn, degrees.
const CREASE_DEG: f64 = 30.0;

fn check_input(op: &str, mesh: &Mesh, layout: Layout, cell_px: u32) -> Result<(), KernelError> {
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
        .find(|p| p.iter().any(|c| !c.is_finite()))
    {
        return fail(format!("mesh point {p:?} is not finite. Re-mesh the part."));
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

    /// Light direction: from the upper left, near the eye.
    fn light(&self) -> [f64; 3] {
        let l = [0, 1, 2].map(|i| self.eye[i] + 0.5 * self.up[i] - 0.3 * self.right[i]);
        unit(l).unwrap_or(self.eye)
    }
}

/// Mesh edges to draw as lines: open boundaries and creases sharper than `CREASE_DEG`.
/// Points are welded by position, so face borders of a per-face triangulation are shared
/// edges and smooth seams (cylinder seams, tangent fillets) are not drawn.
fn feature_edges(mesh: &Mesh) -> Vec<[usize; 2]> {
    use std::collections::HashMap;
    let (lo, hi) = bounds(mesh, |p| p);
    let size = (0..3).map(|i| hi[i] - lo[i]).fold(0.0, f64::max);
    let q = if size > 0.0 { size * 1e-7 } else { 1.0 };
    let key = |p: [f64; 3]| p.map(|c| (c / q).round() as i64);
    let mut weld: HashMap<[i64; 3], usize> = HashMap::new();
    let ids: Vec<usize> = mesh
        .positions
        .iter()
        .enumerate()
        .map(|(i, &p)| *weld.entry(key(p)).or_insert(i))
        .collect();

    let mut sides: HashMap<[usize; 2], Vec<Option<[f64; 3]>>> = HashMap::new();
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|i| ids[i as usize]);
        let [pa, pb, pc] = [a, b, c].map(|i| mesh.positions[i]);
        let n = unit(cross(sub(pb, pa), sub(pc, pa)));
        for (u, v) in [(a, b), (b, c), (c, a)] {
            if u != v {
                sides.entry([u.min(v), u.max(v)]).or_default().push(n);
            }
        }
    }
    let cos_crease = CREASE_DEG.to_radians().cos();
    let mut edges: Vec<[usize; 2]> = sides
        .into_iter()
        .filter(|(_, ns)| match ns.as_slice() {
            [Some(n1), Some(n2)] => dot(*n1, *n2) < cos_crease,
            [_, _] => false,
            _ => true,
        })
        .map(|(e, _)| e)
        .collect();
    edges.sort_unstable();
    edges
}

struct Canvas {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
    depth: Vec<f64>,
}

impl Canvas {
    fn new(width: usize, height: usize) -> Canvas {
        Canvas {
            width,
            height,
            rgb: BACKGROUND.repeat(width * height),
            depth: vec![f64::NEG_INFINITY; width * height],
        }
    }

    fn into_image(self) -> Image {
        Image {
            width: self.width as u32,
            height: self.height as u32,
            rgb: self.rgb,
        }
    }

    fn set(&mut self, i: usize, color: [u8; 3]) {
        self.rgb[3 * i..3 * i + 3].copy_from_slice(&color);
    }

    /// Draws one view into the `cell × cell` square at `origin` (top-left pixel).
    fn draw(
        &mut self,
        mesh: &Mesh,
        edges: &[[usize; 2]],
        cam: &Camera,
        scale: f64,
        origin: (usize, usize),
        cell: usize,
    ) {
        let (lo, hi) = bounds(mesh, |p| cam.project(p));
        let c = cell as f64;
        let x0 = (c - (hi[0] - lo[0]) * scale) / 2.0;
        let y0 = (c - (hi[1] - lo[1]) * scale) / 2.0;
        // Cell-local pixel coordinates (x right, y down) and depth.
        let screen = |p: [f64; 3]| {
            let [u, v, d] = cam.project(p);
            [x0 + (u - lo[0]) * scale, y0 + (hi[1] - v) * scale, d]
        };
        let light = cam.light();

        for t in &mesh.triangles {
            let [pa, pb, pc] = t.map(|i| mesh.positions[i as usize]);
            let Some(n) = unit(cross(sub(pb, pa), sub(pc, pa))) else {
                continue;
            };
            let k = 0.35 + 0.65 * dot(n, light).abs();
            let color = PART.map(|ch| (ch * k).round() as u8);
            self.triangle([screen(pa), screen(pb), screen(pc)], color, origin, cell);
        }

        // Depth slack for lines: two pixels of model depth, so a visible edge is not hidden
        // by the faces it bounds.
        let slack = 2.0 / scale;
        for &[a, b] in edges {
            let (pa, pb) = (screen(mesh.positions[a]), screen(mesh.positions[b]));
            let len = (pb[0] - pa[0]).hypot(pb[1] - pa[1]);
            let steps = (2.0 * len).ceil().max(1.0) as usize;
            for s in 0..=steps {
                let t = s as f64 / steps as f64;
                let p = [0, 1, 2].map(|k| pa[k] + t * (pb[k] - pa[k]));
                let (x, y) = (p[0].floor(), p[1].floor());
                if x < 0.0 || y < 0.0 || x >= c || y >= c {
                    continue;
                }
                let i = (origin.1 + y as usize) * self.width + origin.0 + x as usize;
                if p[2] + slack >= self.depth[i] {
                    self.set(i, EDGE);
                }
            }
        }
    }

    /// Fills the pixels whose centers lie inside the screen triangle `v`, with depth test.
    fn triangle(&mut self, v: [[f64; 3]; 3], color: [u8; 3], origin: (usize, usize), cell: usize) {
        // Evaluated with the endpoints in a fixed order, so two triangles sharing an edge get
        // exactly opposite values and a pixel center on that edge is inside at least one.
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
        let last = cell as f64 - 1.0;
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
                let d = (w[0] * v[0][2] + w[1] * v[1][2] + w[2] * v[2][2]) / area;
                let idx = (origin.1 + j) * self.width + origin.0 + i;
                if d > self.depth[idx] {
                    self.depth[idx] = d;
                    self.set(idx, color);
                }
            }
        }
    }
}
