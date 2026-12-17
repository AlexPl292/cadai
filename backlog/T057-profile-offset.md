---
id: T057
title: Profile offset and face outline as a profile
status: in-progress
priority: 3
depends: []
---

## Goal
ModelMania parts have pockets and windows whose wall follows the outer outline at a constant
thickness: 2013 Phase 1 (3 mm wall around a pocket bounded by R80 arcs and circles), 2010
Phase 1 (8 mm frame around a window), 2011 (3 mm shell wall). SOLIDWORKS users draw these with
Offset Entities. In cadai an agent must recompute every tangent point of the inner outline by
hand. cadai needs a 2D offset of a profile and a way to take the outline of a planar face as a
profile.

## Acceptance criteria
- `outline(face)` (alias `face_profile`, `convert`): the profile of one planar face (outer and
  inner boundaries), on the plane of that face. The argument is a selection of exactly one
  planar face (`part.face(">Z")`). The result works with `extrude`, `pad` and `pocket`.
- `offset2d(profile, distance)` (aliases `offset_2d`, `offset_profile`, `inset` with the sign
  rule below): a profile grown outward by `distance` > 0 or shrunk inward by `distance` < 0,
  with round joins at convex corners when it grows (`kind="arc"`, default) or sharp corners
  (`kind="intersection"`). `inset(profile, d)` is `offset2d(profile, -d)`. Holes in the profile
  move the other way (a ring of width w grows to width w + 2d).
- Analytic checks (provenance next to the values):
  - rect 60 × 40, offset −3 → area 54 · 34 = 1836.
  - rect 60 × 40, offset +5 arc → area 2400 + 2·(60+40)·5 + π·25.
  - rect 60 × 40, offset +5 intersection → area 70 · 50 = 3500.
  - circle r 10, offset +2 → area π·144; offset −2 → π·64.
  - ring (circle r 20 minus circle r 10 via a face outline with a hole), offset +2 → area π·(22² − 8²).
  - a box 60 × 40 × 10, `pocket(outline(top).offset2d(-3), 7)` → volume 24000 − 1836 · 7.
- Golden eval part with a volume from the oracle (build123d `offset` of a 2D face): a plate
  whose outline is two circles joined by a bar, pocketed with a wall of 3.
- Negative checks with line/col and a hint, nothing kept: an offset that makes the profile
  vanish (rect 10 × 10, offset −6); a non-planar face given to `outline`; a selection of several
  faces; distance 0.
- `cad spec` and the modeling skill mention both functions.

## Research

## Result
