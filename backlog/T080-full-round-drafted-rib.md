---
id: T080
title: Full round of a rib with drafted sides
status: done
priority: 4
depends: []
---

## Goal
A cast or moulded rib has drafted sides and a full round top (ModelMania 2024 Phase 2:
"add 5.0° draft", Detail C shows the drafted rib with its rounded top). `full_round` needs
parallel side planes, so it rejects a drafted rib ("no two of its neighbour faces are
parallel planes"). A fillet of both top edges cannot replace it. The round of a drafted rib
is the cylinder tangent to the top face (at its middle) and to both side planes.

## Acceptance criteria
- Reproducer (language test): plate `box(40, 20, 5)`; rib 30 long (x 5..35), 4 wide at the
  top, top at z = 15, centred at y = 10; both rib side planes drafted 5° about the top plane
  (wider at the bottom; the rib ends stay vertical); then `full_round` of the rib top.
  Result: valid single solid, volume 5412.5699 ± 0.01, one cylinder face of radius
  2.182617 ± 1e-5 made by `full_round`.
  Provenance (analytic): R = (w/2)·cos α / (1 − sin α) = 2.1826170 (circle tangent to the
  top line at its middle and to both side lines). Removed area per side = kite
  (centre, top middle, top corner, tangent point) − sector (90° − α)·R²/2 = 0.83160163.
  Volume = 4000 + 30 · (4 + 4 + 20 tan 5°)/2 · 10 − 2 · 30 · 0.83160163 = 5412.56989.
- Parallel sides keep the current result (the existing `full_round` checks stay green).
- Sides drafted by different angles, or not symmetric about the top: a clear error that
  names the face and the angles, not an invalid or wrong solid.

## Research
- Approach: generalise the side pair of `full_round`. A pair is two planar neighbours whose
  normals lie in one plane with the face normal n, whose parts across the face are opposite,
  and whose components along n are equal (sin α each). α = 0 is the old parallel case.
  The top width w is measured in the face plane between the two side lines; the axis lies
  R = (w/2)·cos α / (1 − sin α) below the middle of the top. Corners removed = trapezoid
  (top corners, tangent points at (±R cos α, R sin α) from the axis) extruded along the rib
  − the cylinder. α = 0 gives the old rectangle.
- Depth check: the sides must reach down to the tangent points, R·(1 − sin α).
- Draft limit |α| ≤ 10°: moulding drafts are 0.5–10°. A strongly tapered section (the
  existing check with a 20.6° trapezoid) is a wedge, not a drafted rib, and stays an error.
- Different angles: an error that names both angles in degrees.
- Rejected: OCCT `BRepFilletAPI_MakeFillet` of both top edges (fails for R = w/2, the
  reason `full_round` exists); a variable-radius approach (no gain, the round is exact).

## Result
- `full_round` takes side planes drafted by the same angle |α| ≤ 10° (undercut too). The
  round is tangent to the face middle and both sides; the removed corners are the section
  trapezoid (face corners, tangent points) minus the cylinder. α = 0 is the old path.
- Reproducer: V 5412.57 (analytic 5412.569893), R 2.182617. A rib drafted with
  `faces("#Z").draft(5, XY.offset(15))` gives the same volume.
- Errors: different angles (names both), leaning rib (parallel sides tilted ±α: "leans",
  stand it upright), steeper than 10° (names the angle). Depth check now uses the tangent
  depth R·(1 − sin α).
- Checks: 2 task checks + 2 review checks in `crates/cad-lang/tests/full_round.rs`; all 12
  older `full_round` checks unchanged and green.
- Limit: the 10° cap is a design choice; a 20° tapered section stays an error.
