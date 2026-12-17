---
id: T060
title: Slot and regular polygon profiles
status: done
priority: 3
depends: []
---

## Goal
ModelMania 2023 (Phase 1 and 2, both scored) has a hex pocket (`HEX Ø11 ↧6`) and a
counterbored slot (`Ø6.6 X 8.0 THRU ALL, C'BORE 11 ↧6`). The bench task `slot_plate` mills a
slot with semicircular ends. Today an agent builds a hexagon from six trigonometric points and a
slot from a rectangle and two circles; a wrong sign or a missing half-width gives a wrong part
with no error. build123d and CadQuery have `RegularPolygon` / `SlotCenterToCenter` /
`SlotOverall`; agents know these names.

## Acceptance criteria
- `slot(length, width, at=[0, 0], angle=0, plane=XY)`: a slot profile with semicircular ends.
  `length` is the overall length (end to end, build123d `SlotOverall`), `width` the diameter of
  the ends, `at` the centre, `angle` the direction of the long axis in degrees from local x.
  Alias names include `slot_overall`.
- `slot_center(distance, width, at=[0, 0], angle=0, plane=XY)`: same slot given by the distance
  between the arc centres (build123d `SlotCenterToCenter`); alias `slot_center_to_center`.
- `regular_polygon(diameter, sides, at=[0, 0], angle=0, across_flats=false, plane=XY)`: a
  regular polygon; `diameter` is the circumscribed diameter, or the distance across flats when
  `across_flats=true`. One vertex lies on local +x when `angle=0` (build123d `RegularPolygon`
  default). `sides` has no default (no hidden hexagon).
- Analytic checks (provenance next to the values):
  - slot overall 20 × width 8 → area (20 − 8)·8 + π·16.
  - slot_center 12, width 8 → the same area; slot with angle 90 → bbox 8 × 20.
  - hexagon circumscribed d 11 → area (3√3/2)·5.5²; across flats 11 → area 2√3·5.5².
  - a polygon at `at=[10, 5]` → bbox centre (10, 5).
- The profiles work with `extrude`, `pad`, `pocket`, profile booleans and `fillet2d`.
- Golden eval part from the oracle (build123d): a plate with a hex pocket and a counterbored
  slot (a 2023-like detail with generic sizes).
- Negative checks with line/col and a hint: width ≤ 0; overall length < width; sides < 3;
  non-integer sides.
- `cad spec` and the modeling skill mention them.

## Research
- Approach: language-only builtins. Both shapes are paths of lines and three-point arcs, built
  with `Kernel::make_profile` (as `rect` and `hull`). No kernel change.
- build123d (checked with the oracle env): `SlotOverall(20, 8)` and `SlotCenterToCenter(12, 8)`
  both give area 146.2655 and bbox 20 × 8; `RegularPolygon(5.5, 6)` has a vertex on +x, area
  78.5918; `major_radius=False` gives area 104.7891 and bbox 12.70 × 11, also vertex on +x.
- Decision: `at` is the polygon centre. build123d `align=CENTER` centres the bounding box, which
  moves an odd-sided polygon off its centre; an agent reads drawings dimensioned to the centre.
- Rejected: a `sides` default of 6 (hidden choice); `hexagon()` alias (same reason).
- Edge cases: width ≤ 0, length < width (no straight part), length = width (a circle; also an
  error: use `circle`), sides < 3 or not whole, sides very large (allowed; many short edges).
- Checks: `polygon_sides_are_required` passes on the stub by design: the builtin table already
  makes `sides` required (guard against a later default).

## Result
- Built: `slot` [slot_overall], `slot_center` [slot_center_to_center, slot_cc],
  `regular_polygon` [regular_poly, ngon] in `crates/cad-lang/src/eval.rs`, as paths through
  `make_profile`. No kernel change.
- Checks: 14 language + 1 CLI + golden part `hex_slot_clamp` (build123d, V = 19302.9068).
  13 failed on the `todo!()` stub; `polygon_sides_are_required` passed by design (guard).
- Review: 2 minor findings, both confirmed. `regular_polygon(10, 1e12)` hung; near-degenerate
  sizes gave the kernel's "remove the repeated point" advice. Red checks 3fa9c8b, then fixed: `sides` ≤ 1000, sizes and sides ≥ 1e-6.
- Limits: `at` is the polygon centre, not the bbox centre (differs from build123d
  `align=CENTER` for odd side counts).
