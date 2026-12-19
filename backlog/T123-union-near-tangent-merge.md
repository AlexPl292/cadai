---
id: T123
title: A union next to a 0.001 near-tangency still merges coplanar faces
status: done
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
Found in the Plan dry run of ModelMania 2003 (2026-12-19).
- Probe (debug print in `boolean_shapes`, removed): both merge tries are valid. They fail
  only the volume guard, which uses `BRepGProp::VolumeProperties` (fixed order, no eps).
  On the split sphere faces it is far off: at r = 11.999 the General Fuse result reads
  148193.86, the merges 148318.62 (shared-edges try) and 148199.36 (all-curved-edges
  try), while the true volume is 148064.44 (oracle). The 1e-5 bound is 1.48, so both are
  rejected. cadai's own `precise_volume` (Gauss-Kronrod Green's integral, T113) gives
  148064.460162298 for the fuse and both merges (equal within 1e-12). At r = 11.9 the
  all-curved try passes by luck (0.55 off, bound 1.48).
- Chosen: keep the cheap check; when it fails, compare with `precise_volume` before
  rejecting a try. A face lost by the merge still changes the precise volume by percents,
  so the guard keeps its purpose. The precise volume runs only when the cheap one
  disagrees, so ordinary booleans keep their speed.
- Rejected: always use `precise_volume` (cost on every boolean, 3 integrations of the
  whole part); a third "planes only" merge try (would hide the same noise elsewhere, and
  the shared-edge try is already right); a looser bound (constitution: no loosening to
  get green, and 1e-3 would let a lost small face through).
- Oracle: `crates/cad-lang/tests/oracle/union_near_tangent.py`, `measure.py` (OCCT GK
  eps 1e-9). cadai's precise volume is 1.2e-7 / 1.4e-7 above it on the body (OCCT 7.9.3
  vs 8.0.1 intersection curves); the bound is 1e-6.
- Minimal cases that merge fine today: a plain cylinder at 0.001 from the sphere equator
  with a plate; a hull of 2 circles; the 3-circle hull without the plate. The noise needs
  enough split sphere faces.

## Result
- Built: the merge-volume guard in `boolean_shapes` (`shim.cpp`) rechecks a try that
  the fixed-order volume rejects with the Gauss-Kronrod volume (`precise_volume`, T113)
  before it falls back to the unmerged result. A throw of the integrator rejects the try.
- Checks: `union_near_tangent.rs`, 4 tests; the 2 near-tangent ones red first (3 faces
  on z = 0; fillet failure), the 2 r = 11.9 guards pass on the base by design.
- Numbers: body 148064.4602 vs oracle 148064.4427 (1.2e-7); 2003 Phase 1 model: the
  back plane is now 1 face (was 4), the back outline R3 round works.
- Known limits: when a merge really changes the volume, the precise volume runs up to 3
  times (the boolean result and each try): extra seconds on large parts, only where the
  merge is rejected anyway. ModelMania 2003 "all R3" still has geometric conflicts (4
  thick sphere ring, cbore floors, a front edge 4.5 from a cbore); those errors are
  correct.
