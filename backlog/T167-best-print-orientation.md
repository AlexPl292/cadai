---
id: T167
title: best_orientation - pick the print orientation with the least support
status: done
priority: 3
depends: [T162]
touches: [cad-lang, grammar]
---

## Goal
`printability(part, ...)` (T162) reports overhangs and support area for one `up` direction.
An agent that prints a part also needs to know which way to put it on the bed. cadai has the
exact faces, so it can try every stable flat-face orientation and name the best one, instead
of the agent guessing and re-running `printability` per direction.

## Acceptance criteria
- `best_orientation(part, nozzle=0.4, max_overhang=45, bed=[x, y, z])` returns a direction
  (a vector usable as `up=` of `printability`) and the observation lists the candidates: each
  stable flat-face orientation (a planar face on the convex hull whose outward normal can
  point down, with the centre of mass above the face) with its support area and height.
- The pick has the least support area; ties go to the lower height.
- Checks with analytic answers: a T-shape (best: bar on the bed, support 0), a box (6
  candidates, support 0 each, pick = lowest height), an L-bracket, a part whose only flat face
  is too small to be stable (a cone tip). Oracle: formulas next to the values.
- A part with no flat face gives a clear error that says what to try.

## Research
Chosen approach (all in `cad-lang/src/eval/printability.rs`, no kernel change):
- Candidate directions: one per distinct outward normal n of the planar faces; `up = −n`.
- Per candidate, turn the part into the print frame (`print_frame`, as `printability`).
  The contact faces are the planar faces with normal −z at the lowest z. None → the face
  plane is not on the convex hull (another part of the solid goes lower); skip.
- Stability: the centre of mass, projected along z, lies inside the convex hull (2D) of
  the contact faces' mesh points (a disk's edge gives a polygon of mesh nodes).
  The kernel has no centre-of-mass query; it comes from the closed outward face meshes
  (divergence theorem: Σ signed tetra volume × tetra centroid). Mesh error ~1e-4 of the
  size; enough to decide stability (an edge case exactly on the hull border is not
  decided reliably; it does not matter for printing).
- Support area and overhang area: the overhang part of `printability`, factored out so
  it runs without thin-wall and small-feature checks. Height = bbox z size in the frame.
- Pick: least support area; ties (|a − b| ≤ 1e-3 · max + 1e-9 · diag², the mesh noise of
  curved faces) go to the lower height; the next tie keeps the face order. With `bed=`,
  a candidate that does not fit (height ≤ bed z, footprint fits bed x × y, also turned
  90° about z) is picked only when no candidate fits.
- Value: a vector (`Value::Vector`), usable as `up=`. Each call adds a block to the
  observation (`Model::orientations`): the pick and every candidate with up, support,
  height and bed fit.
- Errors: no planar face → "no flat face" with what to try (`printability(part, up=...)`,
  cut a flat base). Flat faces but none stable → error that names the count of flat
  faces checked and says the centre of mass is above none of them.

Rejected options:
- A kernel `centre_of_mass` query (`BRepGProp`): exact, but a shim change for a value
  the face meshes give to ~1e-4, which is enough for a stability test.
- Convex hull in 3D of the part (hull faces not on the part are support planes too, e.g.
  a slanted plane across the L-bracket): the criteria name only planar part faces.
- Evaluating the full `printability` per candidate: thin-wall face pairs with
  `min_distance` are O(n²) kernel calls and do not depend on the orientation.

Analytic checks (`crates/cad-lang/tests/best_orientation.rs`, formulas there):
- T-shape with a round stem: 6 stable candidates, pick = bar on the bed, support 0.
- Box 10 × 20 × 30: 6 candidates, support 0, pick height 10; with bed [25, 25, 100]
  only up = ±z fits.
- L-bracket: 4 stable candidates (the base end and the upright top are not stable).
- Sphere with a cone whose tip is flat (off the centre of mass) → no stable face error;
  a sphere → no flat face error.

## Result
- Built: `best_orientation(part, nozzle=0.4, max_overhang=45, bed=)` (aliases
  `print_orientation`, `best_print_orientation`) returns the `up` vector. Each call adds an
  observation block: the pick, then every stable candidate (up, support, overhang, height,
  bed fit, tags of the face on the bed). `Model::orientations` holds the results.
- Shared with `printability`: argument checks (`print_params`) and the overhang loop
  (`overhangs`; edge concavity is computed only when a downward face needs the bridge test).
- Review fix: a mirror pair (box with 4 holes, up ±x) measured 337.78 vs 338.26 mm²
  (0.14 %, above the 0.1 % tie band). Cause: the chord mesh (0.3 rad angular step).
  `mesh_overhang` now splits each sphere/cylinder/cone triangle 4 × 4 with nodes on the
  exact surface. Now equal within 1e-4; sphere R10 support 157.071 vs πR²/2 = 157.080
  (−0.006 %, was −0.13 %); the T stem 212.097 vs 212.132.
- Checks: 10 language checks (9 acceptance, 1 review).
- Known limits:
  - Only planar part faces are candidates (no hull facets across gaps, no resting on a
    curved face).
  - Each candidate turns, measures and meshes the whole part (~1 s for a 48-sided prism,
    from the review probe). The centre of mass is recomputed per candidate.
  - Stability uses the mesh centre of mass; a case with the centre exactly on the
    support border is not decided reliably.
