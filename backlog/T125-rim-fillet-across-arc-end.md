---
id: T125
title: A pocket rim fillet that crosses the end of an arc face gives a solid
status: done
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

Iteration research (2026-12-19, all in OCP 8.0.1 on cadai's STEP of `p`; scripts in
`/tmp/t125`, not committed):
- The loose edges are not a wrong pcurve (T122). They are the two BSpline edges where
  the fillet's cylinder (along the tapered-plane rim edge) meets its torus (along the
  arc rim edge), near the kink vertices (−24, ±6, 40). On +x that edge runs across
  the rim at z ≈ 40 (torus area 16.6, cylinder 66.3). On −x it runs from (−24, 8, 40)
  to (−21.317, 6, 34.562): the torus reaches 5.4 below the kink (area 55.2, cylinder
  30.0). Both pcurves are 3.3–3.4 off the 3D curve, so the 3D curve is wrong too.
  The stripe intersection at the kink is wrong, so `repair_loose_pcurves` correctly
  refuses it (no face agrees with the curve).
- The fault depends on the kink angle between the tapered plane and the arc face:
  taper 0°, 2°, 4°, 25° work on both sides; 7° and 10° fail on one side; 15° fails
  on both sides.
- No effect (same tolerance 5.1133, same volume): the edge order given to
  `MakeFillet` (6 rotations); `ChFi3d_Rational`/`QuasiAngular`/`Polynomial`;
  `SetParams` (angular tolerance 1e-3 … 0.3, tighter 3D/2D tolerances); mirror in
  X/Y/Z or a 90° rotation before the fillet and back after it (the fault is
  topological, not positional); `ShapeFix_Shape`; `UnifySameDomain`; the arc split
  into two arcs. In cadai, the arc built as a real cylinder (`cylinder ∩ box`) with the
  seam rotated 0/30/90/180/270° still fails on −x. The arc written the other way
  moves the failure to +x.
- Way out for a model: round the profile kink first
  (`outer.fillet2d(5, at=[[24, 40], [-24, 40]])`). Then both rims round in one call:
  cadai valid, 49415.6; oracle 49415.62642962391 (+x 49496.0035, −x 49496.3893: the
  oracle's two mirror sides differ by 7.8e-6 relative).

## Result
Blocked. The cause is in OCCT's ChFi3d corner computation, where two stripes of one
closed rim meet at a 7–15° convex kink. No API setting, edge order, transform or
healing step tried changes it, and the repair of T122 cannot fix it (the 3D curve is
wrong). Next to try:
(1) Build OCCT with debug output for `ChFi3d_Builder::PerformIntersectionAtEnd` /
`PerformOneCorner` and find where the −x corner takes the wrong solution.
(2) A cadai fallback that rebuilds the corner itself: fillet the rim without the two
kink corners (split the stripes there), then fill each corner with a ball patch.
(3) Fillet by morphological opening near the rim (offset −r, then +r, kept only next to
the selected edges).
The follow-up T127 makes the failure name the kink and give the `fillet2d` way out.

Update 2026-12-20 (T134): done on the patched OCCT (`CADAI_OCCT=local`, patch 0002). The
checks are in `crates/cad-lang/tests/rim_arc_end_fillet.rs`. The one-rim volume above
(49496.426) came from a fill-patch fallback in OCCT. The checks use the exact value
49496.04041285896 (provenance in the test file). With Homebrew's OCCT the rim still fails
with T127's diagnosis.
