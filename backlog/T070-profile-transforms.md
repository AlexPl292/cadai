---
id: T070
title: Move, rotate and mirror profiles
status: in-progress
priority: 5
depends: []
---

## Goal
A profile is fixed to the plane it was drawn on. `win.move(0, 0, 100)` fails with "argument
`shape` of `move` must be a shape, got a profile". To pocket the same window from the top and
the bottom (ModelMania 2025 dry run) the agent must write the whole profile expression twice,
once with `plane=XY.offset(100)` on every primitive. build123d and CadQuery let a sketch be
located or moved (`Location * sketch`, `Plane * sketch`), so agents expect it.

## Acceptance criteria
- `move`, `rotate` and `mirror` accept a profile and return a profile: the same outline and
  holes, on the transformed plane (origin, normal and x direction transformed). Any rigid
  transform keeps a planar profile planar.
- Checks (analytic):
  - `extrude(rect(10, 20).move(0, 0, 5), 3)` has bbox z 5..8, volume 600.
  - `rect(10, 20).rotate(90, X)` extruded by 3: bbox y -3..0, z 0..20 (XY turned about X:
    normal -Y), volume 600.
  - `circle(5).mirror(XY)` extruded by 2 goes to z -2..0 (normal -Z), volume 50π.
  - A profile with a hole (`circle(10) - circle(4)`) moved keeps the hole: extruded volume
    84π·h.
  - Pocket a window profile from the top with `win.move(0, 0, h)`: same volume as the same
    profile written with `plane=XY.offset(h)`.
- `+`/`-` of a moved profile with a profile drawn on the target plane works (same plane).
- Error with position and hint when a transform gets a profile and an argument it cannot use
  (e.g. `mirror(profile, keep=true)`: a profile union with its mirror must be on one plane;
  allow it when the mirror plane is perpendicular to the profile plane, else an error).
- `cad spec` and the modeling skill mention it.

## Research

## Result
