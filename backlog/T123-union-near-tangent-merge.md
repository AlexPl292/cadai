---
id: T123
title: A union next to a 0.001 near-tangency still merges coplanar faces
status: ready
priority: 1
depends: []
---

## Goal
After every boolean, cadai merges faces on one surface (`ShapeUpgrade_UnifySameDomain`,
`boolean_shapes` in `crates/cad-kernel/cpp/shim.cpp`). If no merge try is valid and keeps
the volume, the result stays unmerged. A boss end that is 0.001 inside a sphere equator
(the gap that cadai's own tangent-contact hint tells the agent to make) triggers this
fallback: one flat face of the part stays split into several coplanar faces. A fillet that
runs along that plane then fails at the split edges ("fail with radius 3"), while the same
fillet works when the gap is 0.1. This blocks ModelMania 2003 Phase 1 ("ALL FILLETS R3"):
the back face of the part (hemisphere hub flat face, wall, arm) stays in 4 faces and the R3
round of the back outline fails.

Reproducer (r = 11.999; with r = 11.9 everything below already works):

```
hub = sphere(35) & box(80, 80, 40).move(-40, -40, 0)
boss = extrude(hull([circle(20), circle(11.999, at=[0, 23]), circle(11.999, at=[0, -23])]), 50)
plate = box(100, 20, 10).move(-80, -40, 0)
body = plate + boss + hub
result = body.edges(max_z=0.01, max_x=-36).fillet(3)
```

Today: `body` has 3 planar faces at z = 0 (normal −Z); the fillet fails on the line at
(−54.36, −20, 0).

## Acceptance criteria
- `body` of the reproducer is valid and has exactly one face at z = 0 (`body.face("<Z")`
  works; the face count with normal −Z is 1).
- Its volume matches the oracle within 1e-6 relative. Provenance: build123d model of the
  same union (`make_hull` of the three circle edges, `Pos(-30, -30, 5) * Box(100, 20, 10)`,
  `Sphere(35) & Pos(0, 0, 20) * Box(80, 80, 40)`), measured with `oracle/measure.py`
  (Gauss-Kronrod; build123d `.volume` is ~5 mm³ off here). Plan probe: 147837 (build123d
  `.volume`, not the reference).
- The reproducer `result` (R3 fillet of the plate's z = 0 edges) is a valid solid; volume
  matches the oracle (build123d `fillet(3)` of the same two edges, measured with
  `measure.py`) within 1e-6 relative. Plan probe: OCP 8.0.1 builds it valid with one z = 0
  face.
- The same reproducer with r = 11.9 keeps working (same two checks).
- Every existing boolean check stays green (`coincident_booleans.rs` and the other merge
  checks): a merge that is invalid or changes the volume is still rejected.

## Research
Found in the Plan dry run of ModelMania 2003 (2026-12-19), not yet researched in depth.
- Which merge try fails (validity, volume, or a throw) is not known yet. Both tries run on
  the whole result; a likely fix is a third try that merges only planar faces (or keeps
  every edge of the faces near the near-tangency) before giving up.
- Minimal cases that merge fine: a plain cylinder at 0.001 from the sphere equator with a
  plate (1 face); a hull of 2 circles; the 3-circle hull without the plate.

## Result
