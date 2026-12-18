---
id: T072
title: Booleans on coincident cylindrical faces
status: in-progress
priority: 3
depends: []
---

## Goal
ModelMania 2013 Phase 1 (dry run): a connecting arm whose outline follows the boss circles,
plus boss cylinders of the same radius. `arm + boss` fails with "the result fails
BRepCheck_Analyzer ... sizes that are too small", and a pocket whose wall runs along a boss
fails the same way. Both fail only when the cylinder's seam (the line that closes a
cylindrical face, at local angle 0) lies on the face the two solids share; with the boss
turned so the seam lies elsewhere they work. The message blames sizes, so an agent cannot
find the workaround. This modelling pattern (arm or rib outline tangent to a boss of the same
radius) is common in ModelMania and in brackets. build123d gives the same invalid solid
(`is_valid` False), so this is an OCCT General Fuse limit that cadai must handle.

## Acceptance criteria
Let `tab = extrude(circle(10) + rect(30, 6, plane=plane([-30, -3, 0], Z)), 5)` (a disc with a
tab to -X; its arc covers local angle 0 of `cylinder(10, 20)`).
- `tab + cylinder(10, 20)`: valid, 1 solid, volume 2000π + 5·(180 − 3·√91 − 100·asin(0.3))
  (asin in radians) = 6887.748 (analytic; tab area outside the disc). Same for
  `tab + rotate(cylinder(10, 20), a)` for a = 0, 45, ..., 315.
- `tab & cylinder(10, 20)`: valid, 1 solid, volume 500π.
- Pocket along a boss, for the boss turned by a = 0, 45, ..., 315:
  `part = move(extrude(rect(40, 20), 12), -40, -10, 0) + rotate(cylinder(10, 20), a)`,
  `part.pocket(rect(35, 14, plane=plane([-35, -7, 12], Z)) - circle(10, plane=XY.offset(12)), 9)`:
  valid, 1 solid, volume 9600 + 1400π − 9·(490 − 7·√51 − 100·asin(0.7)) = 10735.997
  (analytic). Today a = 135 and 180 fail.
- Three bosses joined by an outline that follows each boss circle (generic shape, not a
  ModelMania solution), bosses turned by 0, 90, 180, 270: all four give a valid single
  solid with the same volume (within 1e-6 relative) as the analytic value written in the
  test.
- No golden eval changes its volume or area by more than its tolerance; the gate stays green.
- When a boolean still gives an invalid result, the error no longer blames only sizes: it
  names coincident or tangent faces as a cause too.

## Research
Filled in phase 2.

## Result
Filled when closing.
