---
id: T060
title: Slot and regular polygon profiles
status: ready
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

## Result
