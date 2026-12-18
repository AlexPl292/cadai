---
id: T093
title: Round-in-round contact hint names a change that works (boss on a shared cylinder, concave profile arc)
status: ready
priority: 3
depends: []
---

## Goal
A fillet that runs into a tangent contact between a convex and a concave round face hints
"the round boss radius 9 → 8.999, or the hole radius 30 → 29.999". Found in a dry run of
ModelMania 2012 Phase 2 (lever): the arm's bottom edge is a concave R30 profile arc tangent
to the R9 arc around the left hole; a full-height R9 boss cylinder on the same axis is added
(the arm is thinned to 8 by R20 transition cuts, the boss stays 24). The R2 fillet of the red
edges fails at every radius at the R30/R9 contact. Of the two hinted ways, the first fails:
the boss cylinder shares its axis and radius with the profile's R9 arc, so a smaller boss
leaves a 0.001 step where the fillet still fails. Only R30 → 29.999 works. The concave face
is a profile arc, not a hole, so "the hole radius" misleads. The hint must name a change that
works first (or only), and name each touching face by what made it.

## Acceptance criteria
Reproducer (the last statement fails today; outline of the 2012 Phase 2 lever: R6 end at
(0, 30), lines y = 36 and y = 24, R100 top arc, R9 at the holes (76, 0) and (100, 0), R15
between them, R30 tangent to the line y = 24 and to the R9 around (76, 0)):
```
outline = polyline([[0, 36],
  [35.308424, 36.000000],
  arc([73.824868, 28.284796], [106.398068, 6.329670]),
  arc([107.125433, -5.498018], [95.500000, -7.794229]),
  arc([88.000000, -5.784610], [80.500000, -7.794229]),
  arc([72.114762, -8.118185], [67.107147, -1.384615]),
  arc([56.977611, 16.786636], [37.464302, 24.000000]),
  [0, 24],
  arc([-6, 30], [0, 36])])
body = extrude(outline, 24)
top = polyline([[-10, 16], [63, 16], arc([71.944272, 18.111456], [79, 24]), [79, 30], [-10, 30], [-10, 16]], plane=XZ)
cuttop = extrude(top, 200, symmetric=true)
cutbot = cuttop.mirror(plane(origin=[0, 0, 12], normal=Z))
boss = move(cylinder(9, 24), 76, 0, 0)
slot = move(box(60, 100, 8), 82, -50, 8)
holes = group([move(cylinder(4.5, 30), 76, 0, -2), move(cylinder(4.5, 30), 100, 0, -2)])
lever = body - cuttop - cutbot + boss - slot - holes
red = lever.edges() - lever.edges(radius=4.5) - lever.edges("|Y", min_x=78, max_x=80)
result = lever.fillet(red, 2)
```
Arc points: tangent construction (R30 centre (76 − √(39² − 6²), −6); R100 centre
(100 − √(91² − 64²), −64); R15 centre (88, −√(24² − 12²))); the task may recompute them with
more digits.
- `result` is an error at `fillet` that names the tangent contact near (67.107, −1.382, z)
  (two contacts, z ≈ 16.43 and 7.57; 0.01).
- The hint does not suggest `8.999` (the boss radius change that fails) before a change that
  works; it names the R30 change (`29.999`).
- The hint does not call the concave R30 face a "hole". It names the statement that made each
  touching face (`body` for the R30 arc; `boss` and/or `body` for the R9).
- Following the hint (the R30 arc recomputed with radius 29.999), `result` is a valid solid.
  Its volume equals an independent value within 1e-6 relative: build123d oracle (same
  geometry, same edge set; note that a naive build123d edge list of 39 edges failed in the dry
  run, so the oracle must match cadai's selection, seams and smooth edges excluded), or, if
  OCCT through build123d cannot build it, a documented cross-check (e.g. the T089 two-way
  method). Write the provenance.
- Negative / no regression: the T089 checks (`tests/tangent_contact_hint.rs`, boss on a real
  hole wall: either radius shrinks) and the T090 shell checks stay green unchanged.

## Research
Dry run notes (2026-12-18, `/tmp`, not committed):
- Unfilleted lever: cadai 25128.2 mm³, build123d 25128.253 (same geometry).
- cadai: R30 exact fails (contact hint), boss 8.999 fails (18 edges fail alone), R29.999
  works: 24582.1 mm³ (no oracle value yet).
- Detecting "shared cylinder": the convex face at the contact lies on the same cylinder
  (axis, radius) as another face of the part, or carries two tags (profile arc + boss).
  Probing each way out at kernel level is an option only if a radius can be changed without
  re-evaluating the source; otherwise rank by the shared-cylinder test.

## Result
