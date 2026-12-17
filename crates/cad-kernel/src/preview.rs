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

use crate::{KernelError, Mesh};

/// Largest accepted cell size in pixels.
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
    let _ = (mesh, layout, cell_px);
    todo!("T024 render")
}

/// Encodes `image` as an 8-bit RGB PNG. The same image gives the same bytes.
pub fn encode_png(image: &Image) -> Result<Vec<u8>, KernelError> {
    let _ = image;
    todo!("T024 encode_png")
}

/// Renders `mesh` and writes the PNG to `path`. A missing parent directory is an error.
pub fn write_png(
    mesh: &Mesh,
    layout: Layout,
    cell_px: u32,
    path: &Path,
) -> Result<(), KernelError> {
    let _ = (mesh, layout, cell_px, path);
    todo!("T024 write_png")
}
