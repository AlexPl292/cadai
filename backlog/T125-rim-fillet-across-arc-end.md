---
id: T125
title: A pocket rim fillet that crosses the end of an arc face gives a solid
status: ready
priority: 1
depends: []
---

## Goal
A closed pocket rim on a side wall that runs across the joint of a tapered plane and an
arc face (a 2D `arc` in the extruded profile) fails to fillet on the side where the arc
ends, and works on the mirror side where the arc starts. OCCT's
`BRepFilletAPI_MakeFillet` returns a solid with an edge of tolerance ≈ 5 (radius 2);
cadai's guard rejects it ("faces do not close up"), and the T122 pcurve repair
(`repair_loose_pcurves` in `crates/cad-kernel/cpp/shim.cpp`) does not fix this case.
Reversing the arc's direction in the profile moves the failure to the other side, so it
is a parametrisation fault, not geometry. Found in the dry run of ModelMania 2018
Phase 2 ("R2 everywhere" on arms with side pockets): the two pocket rims fail together,
the other one works alone.

Reproducer (mirror-symmetric in x):

```
xb = 24 - 40 * tan(7)
outer = polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)
body = extrude(outer, 20, symmetric=true)
pocket = extrude(rect(80, 60, center=true, plane=XZ).move(0, 0, 40) - rect(36, 80, center=true, plane=XZ).move(0, 0, 40), 12, symmetric=true) & box(80, 12, 25).move(-40, -6, 20)
p = body - pocket
rim = p.edges(created_by=pocket) & p.edges(convex=true)
result = rim.fillet(2)
```

`rim` has 12 edges (6 per side). `(rim & p.edges(min_x=0)).fillet(2)` works today;
`(rim & p.edges(max_x=0)).fillet(2)` and `rim.fillet(2)` fail.

## Acceptance criteria
- `rim.fillet(2)`, `(rim & p.edges(max_x=0)).fillet(2)` and `(rim & p.edges(min_x=0)).fillet(2)`
  each give a valid solid whose largest edge and vertex tolerance is at most 1e-3.
- Volumes within 1e-6 relative (provenance: oracle OCP 8.0.1 on cadai's STEP export of
  `p`, `BRepGProp::VolumeProperties` eps 1e-9; mirror symmetry for the side where OCCT
  gives a loose edge):
  - `p`: 49576.80474307907.
  - one rim (either side): 49496.42624490228 (OCP fillet of the +x rim, tolerance 1e-4;
    the −x rim is its mirror image).
  - both rims: 49576.80474307907 − 2 × (49576.80474307907 − 49496.42624490228)
    = 49416.04774672549 (the rims share no face that one round could change for the
    other: the pockets are 36 apart).
- The same profile with the arc written the other way
  (`polyline([[xb, 0], [-xb, 0], [-24, 40], arc([0, 64], [24, 40]), [xb, 0]], plane=XZ)`)
  gives the same three volumes.
- Every existing check of the "faces do not close up" guard and of T122 stays green.

## Research
Found in the Plan dry run (2026-12-19), not yet researched in depth.
- OCP 8.0.1 raw fillet of the −x rim: `IsDone`, `BRepCheck_Analyzer` valid, largest edge
  and vertex tolerance 5.1133, volume 49492.4520 (4 mm³ off the mirror value). +x rim:
  tolerance 1e-4, 49496.4262. Homebrew OCCT 7.9.3 (cadai) behaves the same as far as
  cadai's guard shows.
- Start: find the loose edge (which face, which pcurve is off), and why
  `repair_loose_pcurves` returns false (no whole-period shift closes the wire? curve
  agrees with no face? shared with the input?).
- Rejected in the plan: round disjoint edge groups one after another. In the reproducer
  the −x rim fails after the +x rim too (same two arc edges). In the 2018 model the
  sequential order happened to work, so the defect is in the −x rim itself.
