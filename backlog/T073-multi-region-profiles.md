---
id: T073
title: Profiles of several regions for pocket and extrude
status: ready
priority: 4
depends: []
---

## Goal
ModelMania 2013 Phase 1 (dry run): the arm pocket is the arm outline inset by 3 minus the
boss discs. The big boss splits it into two regions, so `offset2d(outl, -3) - circle(20)`
fails with "the result splits into 2 separate regions"; the hint says to cut each piece out
of its own profile. Getting the pieces needs hand-made half-plane polygons through the boss
centre. A CAD sketch with several closed contours is normal input for a cut-extrude
(SOLIDWORKS, build123d `BuildSketch` with several faces), so agents expect it to work.

## Acceptance criteria
- Profile `-` and `&` may return a profile of several separate regions (holes allowed in
  each). Profile `+` of profiles that do not touch stays an error (the existing check).
- `pocket`, `extrude`, `pad` accept a several-region profile: the result is the same as
  using each region on its own. Checks (analytic):
  - `box(100, 20, 10).pocket((rect(90, 10, plane=plane([5, 5, 10], Z)) - rect(10, 20, plane=plane([45, 0, 10], Z))), 4)`:
    volume 20000 − 4·(90·10 − 10·10), 1 solid.
  - `extrude(rect(30, 10) - rect(10, 10, plane=plane([10, 0, 0], Z)), 5)`: 2 solids,
    volume 1000 (a value of several solids, like a pattern); `box + it` follows the
    one-solid rule.
- Operations that need one region (`fillet2d`, `offset2d`, `outline`, `loft`, `sweep`,
  `revolve`, `hull` items) give an error at the call that names the region count and says
  to split the profile, or work per region; the chosen behaviour is written in `cad spec`
  and checked.
- `cad spec` states that `-` and `&` may give several regions.

## Research
Filled in phase 2.

## Result
Filled when closing.
