---
id: T083
title: Fillet error names a cut that ends flush with an outer face
status: done
priority: 3
depends: []
---

## Goal
A window cut through an arm that meets a ring (ModelMania 2023 Phase 1: box cut from the arm
bottom up to the arm top, x -30..0) also cuts the ring wall below the arm top. There the cut
leaves a ceiling face on the plane of the arm top, facing the other way. The convex rim edge
on the arm top runs into the concave ceiling edge along one line: a tangent junction, and the
window fillets fail at every radius. cadai finds the junction (T077), but the hint says to
make a hull face narrower at a boss, which does not apply: there is no hull. The working
fixes are: end the cut clearly past the plane, or fillet only the rim edges on the outer
face. Found in a dry run of ModelMania 2023 (both phases).

## Acceptance criteria
- Reproducer (language test):
  ```
  plate = box(60, 30, 10)
  boss = cylinder(15, 30).rotate(-90, X).move(60, 0, 20)
  body = plate + boss
  win = body - box(25, 10, 20).move(30, 10, -10)
  f = win.fillet(win.edges(created_by=win), 1)
  ```
  `f` is an error at `fillet`. The message contains "tangent junction" and a point within
  0.01 of (60 - sqrt(125), 10, 10) or (60 - sqrt(125), 20, 10) (where the cylinder r15 at
  z 20 meets the plane z = 10). It says that a cut face lies on the plane of another face
  (contains "same plane"). The hint names both fixes: end the cut past that plane by at least
  twice the size, or fillet the edges on the outer face without the edges of the cut face.
  The hint does not contain "hull".
- Following the first fix works: the same with the cut top at z = 12
  (`.move(30, 10, -8)`) is a valid solid; its volume matches the build123d oracle of the same
  construction within 1e-6 relative.
- Following the second fix works: with the cut top at z = 10, a fillet R1 of the window edges
  on the plate top only (`win.edges(created_by=win, min_z=9.9, max_x=45)`) is a valid solid;
  volume matches the build123d oracle within 1e-6 relative.
- No regression: the T077 hull reproducers keep the hull hint (existing checks in
  `crates/cad-lang/tests/tangent_junction.rs` stay green unchanged).
- `cad spec` and the modeling skill state the rule in one sentence each.

## Research
- Measured in cadai (R1, all cut-face edges): cut top at z = 10 fails with the junction;
  10.001 to 10.2 fail on the short arcs where the cut walls meet the cylinder (ordinary
  "fails alone" message); 11 fails on the same arcs; 12 and 13 work. So the hint asks for
  at least twice the size past the plane. Rim edges on the plate top only (z = 10, flush
  cut): works; the fillet stops at the junction.
- build123d gives the same volumes as cadai for both fixes (oracles in
  `crates/cad-lang/tests/oracle/flush_cut_{raised,rim}.py`).
- Detector: extend the kernel junction query with a kind. Flush = among the faces of the
  convex and the concave edge at the junction there are two different planar faces on one
  plane with opposite normals (plate top +Z and the cut ceiling -Z). The hull case (T077)
  has one plate-top face shared by both edges, so it keeps its hint.
- Rejected: an automatic offset of the cut (a silent geometry change); a generic hint for
  every junction (the hull fix is specific and verified, keep it).
- ModelMania 2023 Phase 1: the window is the same construction (arm top z = -10, ring wall
  under it). The drawing does not settle how far up the official cut goes.

## Result
- `Kernel::tangent_junctions` returns `TangentJunction { point, flush }`. flush: a face of
  the convex edge and a different face of the concave edge are planes on one plane with
  opposite outward normals (shim.cpp).
- Fillet/chamfer errors with a flush junction say "a cut face lies on the same plane as an
  outer face" and give both fixes; other junctions keep the T077 hull hint.
- Checks: 4 language tests. 2 failed first (message, spec/skill); the 2 oracle checks lock
  the verified fixes (35392.319900784365, 35533.690594520274, build123d).
- ModelMania 2023 Phase 1 window fillet now gets the flush hint.
- Known limit (review): when one selection has both a flush and a hull junction, the error
  names only the flush ones; the hull error comes on the next try.
