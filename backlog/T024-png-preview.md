---
id: T024
title: PNG preview of a part
status: ready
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

## Result
