---
id: T162
title: Printability check - overhangs, thin walls, bed fit, best orientation
status: done
priority: 3
depends: []
touches: [cad-kernel, cad-lang]
---

## Goal
A slicer says late and vaguely that a part prints badly. cadai has the exact B-Rep, so it can
tell the agent early and precisely: "face 'roof' overhangs 70° over 12 cm² at z=30, needs
support; wall 0.6 mm at the snap tab is below 2 nozzle widths". This is an advantage over
mesh-based tools and fits the observation-first design.

## Acceptance criteria
- `printability(part, nozzle=0.4, max_overhang=45, bed=[x, y, z], up=[0,0,1])` returns, and
  the observation prints: overhang faces (area, worst angle, location, bridge vs overhang),
  thin walls (< 2 × nozzle) and small holes/pins (< nozzle), bed fit, support area estimate.
- (Moved to T167: `best_orientation(part)`.)
- Checks with analytic answers: a box (no supports), a T-shape (known overhang area), a 45°
  and a 60° chamfered roof (threshold), a sphere (support area formula), a 0.5 mm fin (thin
  wall), a part 1 mm larger than the bed. Oracle: formulas, written next to the values.
- `expect` can assert printability (e.g. `expect(printability(p).support_area, 0)`).

## Research
Split (rule 7, split 1 of this goal): `best_orientation` moves to T167 (`depends: [T162]`).
T162 keeps `printability` and its `expect` keys.

Chosen approach (all geometry in cad-lang on kernel queries; one new kernel query):
- Frame: the part is rotated so that `up` is +z (identity for the default up). The bed is the
  plane z = z_min of the part. Locations in the report are in that frame.
- Overhang: a surface point with outward normal n has c = −n·z. Its angle from vertical is
  α = asin(c). It needs support when α > max_overhang (+1e-6° so that a 45° face at the 45°
  limit passes). A planar face at z_min with n = −z is a bed contact, not an overhang.
- Planar faces: exact normal and area from `faces()`. Curved faces: `face_meshes` (new kernel
  query: one triangle mesh per face, in `faces()` order). For spheres and cylinders the vertex
  normals are exact (radial from the centre / axis), c is linear on a triangle, and the
  triangle is clipped at c = sin(max_overhang); other surfaces use the triangle normal.
- Overhang area = surface area of the support region. Support area = its shadow on the bed,
  ∫ c dA (the area a slicer fills with support).
- Bridge: a horizontal downward planar face whose neighbours across two edges with no common
  vertex go below it (walls on two opposite sides). Bridges are listed with `bridge_area`
  and are not in the support area (slicers bridge them). One anchored side = overhang.
- Thin walls: pairs of planar faces with opposite normals that face each other across
  material, plane distance d < 2 × nozzle, and `min_distance(face, face)` = d (their
  projections overlap).
- Small holes/pins: cylinder faces with diameter < nozzle; a hole when the mesh normals point
  to the axis, a pin otherwise.
- Bed fit: bbox sizes in the up frame against `bed=[x, y, z]` (no turn about z is tried).
- Value: `printability(...)` returns a report value. Its text goes into the observation
  (one block per call). `expect(report, support_area=0, overhang_area=, bridge_area=,
  thin_walls=, small_holes=, small_pins=, fits_bed=true, tol=)` checks it.
  Rejected: field access `printability(p).support_area` (a grammar change in the parser,
  EBNF and GBNF for one use; `expect(part, volume=...)` already has the keyword form).

Rejected options:
- Whole-part mesh (`mesh`) for all faces: loses the face for each triangle, so no per-face
  report and no exact planar areas.
- Triangle-normal classification on spheres: the threshold ring error is ~1 triangle wide
  (percent level); clipping with exact vertex normals is second order.

Edge cases: a sphere touches the bed in a point, so its whole lower cap needs support
(shadow πR²/2 at 45°); a face exactly at the limit passes; `up` must be non-zero; nozzle > 0;
0 < max_overhang < 90; bed sizes > 0.

## Result
- Built: `printability(part, nozzle=0.4, max_overhang=45, bed=, up=)` (aliases
  `print_check`, `printable`) returns a report value. Each call adds a block to the
  observation: totals, up to 5 lines each of overhangs, bridges, thin walls and small
  holes/pins, and bed fit. `expect(report, support_area=, overhang_area=, bridge_area=,
  thin_walls=, small_holes=, small_pins=, fits_bed=, tol=)` checks it.
- Kernel: `face_meshes` gives one outward mesh per face, in `faces()` order.
- Accuracy:
  - Planar faces are exact.
  - Sphere R10: support 156.87 vs πR²/2 = 157.08 (−0.13 %); cap 183.81 vs 184.03. The
    residual is the flat-triangle area deficit.
  - Cones use a fitted slope, so a 45° cone passes the 45° limit.
- Checks: 18 language checks (13 acceptance, 5 review) and 3 kernel checks.
- Known limits:
  - Only planar and coaxial-cylinder thin walls are found.
  - Splines and tori use the triangle normal, so a face exactly at the limit can show a
    small overhang.
  - A bridge needs two facing vertical planar walls that span the face.
  - Bed fit tries no turn about z.
  - Coordinates are in the print frame (rotated when up ≠ +z).
- `best_orientation` is T167.
