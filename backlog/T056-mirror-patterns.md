---
id: T056
title: Mirror and linear / circular patterns of a feature
status: ready
priority: 4
depends: []
---

## Goal
ModelMania parts repeat features: 2026 has 4X holes and 4X R10 bosses mirrored about two planes
and a Phase 2 that changes the hole pattern to 3; 2025 has "4 PLCS" hooks. SOLIDWORKS users
model these with Mirror, Linear Pattern and Circular Pattern. cadai can only list hole points.
An agent must write each copy by hand, which costs tokens and turns and gives errors.

## Acceptance criteria
- `mirror(shape, plane)` (alias `mirrored`): the mirror image of a shape about a plane value.
  `mirror(shape, plane, keep=true)` returns shape + its mirror image as one part (one solid,
  same union rule as `+`).
- `pattern_linear(shape, direction, count, spacing)` and
  `pattern_circular(shape, count, angle=360, axis=Z, origin=[0, 0, 0])` (aliases
  `linear_pattern`, `circular_pattern`, `polar_pattern`): the union of `count` copies of a shape
  (a tool body). The agent uses the result with `+` or `-`: `plate - pattern_circular(bolt, 6)`.
  With `angle=360` the copies are spread over the full circle (no copy on top of the first);
  with a smaller angle the last copy lands on `angle`.
- Copies of a tool may be disjoint (a pattern of holes); the "one connected solid" rule applies
  only when the pattern is added to or cut from a part. The spec states this.
- Faces of the copies keep the tags of the original (`created_by` still selects them).
- Golden eval parts with volumes from an analytic formula or the oracle (build123d `mirror`,
  `PolarLocations`, `GridLocations`), provenance next to the values:
  a plate with 6 holes on a bolt circle; a plate with a 3 × 1 linear row of slots;
  a part made of a half and its mirror image.
- Negative checks with line/col and a hint, nothing kept: `count` < 1 or not an integer;
  zero direction vector; zero spacing; `angle` 0.
- `cad spec`, the GBNF grammar (if it lists built-in names) and the modeling skill mention them.

## Research
Filled in phase 2. Start points: `gp_Trsf::SetMirror(gp_Ax2)` with `BRepBuilderAPI_Transform`
(check face orientation after a mirror); how `move`/`rotate` keep tags in `crates/cad-core`;
build123d `mirror()` and `PolarLocations` semantics for angle < 360.

## Result
Filled when closing.
