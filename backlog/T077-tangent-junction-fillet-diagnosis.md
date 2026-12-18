---
id: T077
title: Fillet errors name a tangent face junction
status: ready
priority: 3
depends: []
---

## Goal
An arm or web drawn as the hull of two boss circles has side faces that are tangent to the
boss walls: the edge between the arm side and the boss is smooth. A fillet of the arm's top
edge then runs (OCCT follows tangent chains) from the convex top edge into the concave edge
where the arm top meets the boss, and fails at every radius; build123d fails the same way.
Today the error says "fillet the failing ones with a smaller radius", which cannot help, so
an agent loops on radii. Making the arm 0.001 narrower than the boss on each side (hull
circle r - 0.001 at the boss) makes the same fillet work; the volume changes only by the
removed strip. Found in a dry run of ModelMania 2009 Phase 1 (drafted arm with a web tangent
to the Ø25 boss): all R2 web top edges failed until the hull circle was 12.4 instead of 12.5.

## Acceptance criteria
- Reproducer A (language test):
  ```
  plate = extrude(rect(100, 25, plane=plane([0, -12.5, 0], Z)), 6)
  boss = cylinder(12.5, 20).move(100, 0, 0)
  body = plate + boss
  f = body.fillet(body.edges(created_by=plate, min_z=5.9, max_z=6.1, type="line"), 2)
  ```
  `f` is an error at `fillet`. The message says the edges run into a tangent junction
  (contains "tangent") and gives its place: a point within 0.01 of (100, 12.5, 6) or
  (100, -12.5, 6). The hint says no radius helps there and names the fix: make the face
  that meets the boss tangentially 0.001 narrower so it lies inside the boss (e.g. the hull
  circle 0.001 smaller). The hint does not suggest a smaller radius.
- Reproducer B: the hull form, `plate = extrude(hull([circle(30), circle(12.5, at=[125, 0])]), 6)`,
  `boss = cylinder(12.5, 20).move(125, 0, 0)`, fillet of the plate top edges at z = 6
  except the boss edges, R2: same error content as A, place within 0.01 of a tangent point
  of the hull on the r = 12.5 circle at z = 6.
- Following the hint works: A with the plate 25 - 0.002 wide (y from -12.499) and the
  plate/boss top junction arcs added to the selection evaluates to a valid solid; its volume
  matches the build123d oracle of the same construction within 1e-6 relative.
- No false alarm: a fillet failure without a tangent junction (a too-large radius on a box
  edge) keeps its message without the word "tangent"; a fillet that works today on a part
  with smooth edges (a filleted box, then a fillet of another edge) still works.
- `cad spec` and the modeling skill state the rule in one sentence each.

## Research

## Result
