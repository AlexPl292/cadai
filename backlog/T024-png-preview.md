---
id: T024
title: PNG preview of a part
status: done
priority: 8
depends: [T008]
---

## Goal
Visual feedback: an agent looks at a PNG of its part to catch errors that numbers miss.

## Acceptance criteria
- PNG of the result part (OCCT tessellation + software raster, no GPU, no window).
- Single isometric view and a 4-view option (front, top, right, iso) in one image.
- Deterministic: the same model gives the same bytes.
- Check: the silhouette of a box seen from the front fills the expected pixel rectangle
  (analytic from the projection); a hole is visible as background pixels in the top view.

## Research
Approach: `cad_kernel::preview`, a software rasterizer over the T023 `Mesh` (OCCT tessellation).
No GPU, no window, no OCCT visualization toolkit (V3d needs an OpenGL context).
- API: `render(mesh, layout, cell_px) -> Image` (RGB pixels, testable), `encode_png(&Image)`,
  `write_png(mesh, layout, cell_px, path)`. `Layout::Single(View)` or `Layout::FourView`.
- Views (build123d/FreeCAD names, orthographic): front = seen from −Y (screen right = +X, up = +Z);
  top = from +Z (right = +X, up = +Y); right = from +X (right = +Y, up = +Z);
  iso = from (1, −1, 1) (front-right-top), up = +Z projected.
- Framing rule (documented so checks are analytic): margin 10 %. Single view: scale =
  0.8·cell / max(projected width, height), projected bbox centered in the cell. Four-view sheet
  (2×2, third-angle: `top | iso` over `front | right`): the three orthographic views share
  scale = 0.8·cell / max(dx, dy, dz) so sizes compare across views; iso fits its own extent.
- Raster: z-buffer, a pixel is covered when its center is inside the projected triangle (top-left
  rule not needed: shared edges cover once or twice with the same color). Flat Lambert shading
  from a light near the eye; part color never reaches pure white; background pure white.
  Feature edges (dihedral angle > 30°, and open boundaries) drawn dark with a depth test, so
  the agent sees face borders on flat-shaded parallel faces.
- PNG: `png` crate (0.18, pure Rust, fixed settings → deterministic bytes). Tests decode with
  the same crate's decoder, an implementation independent of the rasterizer.
- Rejected: OCCT `V3d`/offscreen OpenGL (needs GPU/window, nondeterministic drivers);
  `tiny-skia` (2D only, no z-buffer); hand-written stored-deflate PNG (files 10× larger);
  anti-aliasing (blurs the analytic silhouette edge, more nondeterminism surface).
- Edge cases: empty mesh → error; cell size 0 or > 4096 → error; flat part (zero extent in a
  view, e.g. a face seen edge-on) → a line, no division by zero; indices out of range → error.

## Result
- Built: `cad_kernel::preview` — `render` (RGB `Image`), `encode_png`, `write_png`;
  `Layout::Single(View)` (front, top, right, iso) and `Layout::FourView` (third-angle 2×2 sheet,
  shared scale for orthographic views). Z-buffer raster, flat Lambert shading, feature edges
  (open boundaries and creases > 30°, points welded so seams and tangent borders are hidden).
- Checks: 7 in the test commit + 3 review checks (2 seen red, iso orientation passed at once:
  coverage). Provenance analytic (projection + framing rule).
- Numbers: 400 px four-view sheet of a plate with hole and boss ≈ 9 KB PNG; full kernel suite
  unchanged; evals 12/12.
- Known limits: no anti-aliasing; no view labels in the sheet (layout documented instead);
  silhouette lines of curved faces are not drawn (shading shows them); depth slack of 2 px may
  show an edge that lies just behind a face.
