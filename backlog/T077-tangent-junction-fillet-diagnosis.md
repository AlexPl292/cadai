---
id: T077
title: Fillet errors name a tangent face junction
status: done
priority: 3
depends: []
---

## Goal
An arm or web drawn as the hull of two boss circles has side faces that are tangent to the
boss walls: the edge between the arm side and the boss is smooth. A fillet of the arm's top
edge then runs (OCCT follows tangent chains) from the convex top edge into the concave edge
where the arm top meets the boss, and fails at every radius; build123d fails the same way.
Today the error says "fillet the failing ones with a smaller radius", which cannot help, so
an agent loops on radii. A tiny nudge does not help either: with the arm 0.001 or 0.05
narrower per side the arm side meets the boss at a near-zero angle and the fillet still
fails at every radius. With the arm 0.1 narrower per side (hull circle r - 0.1 at the boss)
the fillet works. Found in a dry run of ModelMania 2009 Phase 1 (drafted arm with a web
tangent to the Ø25 boss): all R2 web top edges failed until the hull circle was 12.4
instead of 12.5.

## Acceptance criteria
- Reproducer A (language test):
  ```
  plate = extrude(rect(100, 25, plane=plane([0, -12.5, 0], Z)), 6)
  boss = cylinder(12.5, 20).move(100, 0, 0)
  body = plate + boss
  f = body.fillet(body.edges(created_by=plate, min_z=5.9, max_z=6.1, type="line"), 2)
  ```
  `f` is an error at `fillet`. The message says the edges run into a tangent junction
  (contains "tangent junction") and gives its place: a point within 0.01 of (100, 12.5, 6)
  or (100, -12.5, 6). The hint says no radius helps there and names the fix: make the face
  that meets the boss tangentially 0.1 narrower so that it meets the boss at a clear angle
  (e.g. the hull circle 0.1 smaller). The hint does not suggest a smaller radius.
- Reproducer B: the hull form, `plate = extrude(hull([circle(30), circle(12.5, at=[125, 0])]), 6)`,
  `boss = cylinder(12.5, 20).move(125, 0, 0)`, fillet R2 of the plate edges at z = 6 that
  are not boss edges: same error content as A, place within 0.01 of a tangent point of the
  hull on the r = 12.5 circle at z = 6: (125 + 12.5 s, ±12.5 sqrt(1 - s²), 6), s = 17.5 / 125.
- Nearly tangent: A with the plate 0.001 narrower per side (y from -12.499, 24.998 wide)
  gives the same error content, with the place within 0.2 of (100, ±12.5, 6).
- Following the hint works: A with the plate 0.1 narrower per side (y from -12.4, 24.8
  wide) evaluates to a valid solid; its volume matches the build123d oracle of the same
  construction within 1e-6 relative.
- No false alarm: a fillet failure without a tangent junction (a too-large radius on a box
  edge, the T065 step fixture) keeps its message without the word "junction"; a fillet that
  works today on a part with smooth edges (a box with R3 vertical edges, then R1 on the top
  edges) still works.
- `cad spec` and the modeling skill state the rule in one sentence each.

## Research
- Cause: OCCT fillets run along tangent chains. At the vertex where the plate side meets
  the boss tangentially, the convex top edge continues G1 into the concave edge where the
  plate top meets the boss. A fillet stripe cannot change from convex to concave: it fails
  at every radius (R2 to R0.05 tried), in build123d too.
- Nudges measured (plate inset per side, R2 of the three top lines): 0.001, 0.01, 0.05 fail
  at every radius in cadai and build123d (the side meets the boss at 0.7°, 2.3°, 5.1°: the
  convex line meets a nearly parallel concave arc). 0.1 (7.3°), 0.2, 0.5 work; cadai equals
  build123d (0.1: 23040.587). With the junction arc also selected, build123d gives a bulging
  result (bbox past the boss) below 0.1 inset: another reason not to advise 0.001.
- Detector (`tangent_junctions`, shim.cpp): per vertex, the edges at it with two faces, typed
  by `ChFi3d::DefineConnectType` (convex/concave); a junction is a convex and a concave edge
  whose directions at the vertex are within 10° of each other (one continues the other).
  Collinear convex→concave edges need tangent or nearly tangent faces, so ordinary corners
  do not match.
- Rust: as for contacts, keep junctions at an end of an edge of the tangent chain of the
  selection; blame them only when a tenth of the size fails too.
- Rejected: an automatic inset (a silent geometry change); the 0.001 hint of the tangent
  contact case (fails here, see above).

## Result
- `Kernel::tangent_junctions` (shim.cpp, `ChFi3d::DefineConnectType`): vertices where a
  convex and a concave edge lie along one line (within 10°). The edges usually leave the
  vertex the same way (the plate top line and the plate/boss arc beside it), so the test is
  on |cos|, not on continuation.
- Fillet/chamfer errors name junctions at the ends of the selection's tangent chain when a
  tenth of the size fails too (after the contact check, before the sliver check).
- Hint (after review): narrow the arm by 1% of the boss radius, at least 0.1. The needed
  inset grows with r (side must meet the wall at about 7°): r = 25 needs 0.25, r = 50 0.5.
- Checks: 8 language tests (1 review check); oracle `crates/cad-lang/tests/oracle/
  tangent_junction_nudged.py` 23040.586874420685.
- ModelMania 2009 Phase 1 dry run: the drafted web now gets this error at the Ø25 boss;
  with the hull circle 12.4 every R2 edge but one underside edge (my selection) fillets.
  Before fillets 82000 mm³ vs official 84650 (rib taper approximated; not finished).
- Limits: the 10° window and the 1% rule are measured on plate/cylinder cases only; a
  junction at a drafted cone is detected (2009 model) but the inset rule is not measured there.
