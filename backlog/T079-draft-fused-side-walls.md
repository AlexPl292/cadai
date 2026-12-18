---
id: T079
title: Draft the side walls of a fused part
status: done
priority: 3
depends: []
---

## Goal
A draft of the side walls fails in cadai on a fused part where plain OCCT succeeds.
Found in a dry run of ModelMania 2024 Phase 2 ("add 5.0° draft"): the plate (R8 corners)
fused with the cross lug, then `faces("#Z").draft(5, offset(XY, 5))`, fails with "the
result fails BRepCheck_Analyzer". `BRepOffsetAPI_DraftAngle` with the same faces, pull,
angle and neutral plane gives a valid solid on the same part built by build123d, and on
cadai's own STEP export of the part. So cadai's in-memory shape, not the geometry, makes the
draft fail. The error says "sizes too small", which cannot help.
Without corners (a plain box + lug), or with neutral plane XY, cadai drafts the part.
The workaround (draft plate and lug apart, then fuse) is not obvious to an agent.

## Acceptance criteria
- Reproducer (language test):
  ```
  p = extrude(rect(60, 30).fillet2d(8), 5) + cylinder(10, 30).rotate(-90, X).move(20, 0, -5)
  d = p.faces("#Z").draft(5, offset(XY, 5))
  ```
  `d` is a valid single solid with volume 17008.3708 ± 0.01.
  Provenance: analytic. Plate ∫₀⁵ (A + P·s + π·s²) dz with s = (5 − z)·tan 5°,
  A = 1800 − (4 − π)·64, P = 116 + 16π → 8908.1409; lug below z = 0:
  ∫₋₁₅⁰ 2√(100 − (z + 5)²) · (30 + 2(5 − z)·tan 5°) dz → 8100.2299 (the lug above z = 0 lies
  inside the drafted plate). Sum 17008.3708. build123d (`RectangleRounded` + `Cylinder`,
  `BRepOffsetAPI_DraftAngle` on the side planes) gives 17008.370780983; the same OCCT call on
  cadai's STEP export of `p` gives 17008.370780983.
- Same reproducer with the plate `rect(60, 30).fillet2d(8, at=[0, 0]).fillet2d(8, at=[0, 30]) + circle(15, at=[60, 15])`
  (the ModelMania 2024 Phase 2 outline): a valid single solid; volume from build123d or an
  analytic formula, written in the test.
- No regression: every existing draft check stays green.

## Research
- Reproduced in plain OCP (probe outside the repo): `MakeFillet2d` face → prism, fuse with the
  lug, `UnifySameDomain` as cadai does, then `BRepOffsetAPI_DraftAngle` on the side planes
  (the corner cylinders follow by tangency). `IsDone`, volume 17008.370780983, but
  `BRepCheck_Analyzer` fails. Without the merge the draft is not done at all.
- The invalid items: one edge, the tangent line between the drafted side plane y = 30 and
  the drafted corner (now a cone) at (52, 30.2, 2.5), its two faces and the shell. The edge
  has tolerance 1e-7, but its curve and pcurves disagree by more (not same-parameter).
- `BRepLib::SameParameter(result, 1e-7, forced)` on the draft result makes it valid; max
  tolerance 9.5e-7, volume unchanged. `ShapeFix_Shape` also works. Fixing the input (copy,
  `ShapeFix_Shape`, `BRepTools::Clean`, `SameParameter`, unused pcurves) does not help.
- build123d's `RectangleRounded` part and cadai's STEP export draft valid: other edge
  parametrizations, so the tangent edge comes out in tolerance by chance.
- The ModelMania outline (half disc r 15) fails differently: OCCT's own tangent propagation
  from the planes leaves the r 15 cylinder undrafted (volume 13117.7, invalid), and
  `SameParameter` cannot fix that.
- Adding the whole tangent chain explicitly, curved faces first, gives valid results for
  both outlines with no repair (17008.370780983, 18939.098743119). Planes first still fails
  on outline 1, so the order matters.
- Chosen: the shim collects the tangent chain of the picked faces itself (neighbours over
  G1 edges that are walls along the pull: planes with normal ⊥ pull, cylinders/cones with
  axis ∥ pull) and adds it to `BRepOffsetAPI_DraftAngle`, curved faces first. Other tangent
  neighbours (a fillet to the top) are left to OCCT's propagation as before.
- Rejected: `SameParameter` on an invalid result (fixes outline 1 only; first attempt, dropped);
  `ShapeFix_Shape` on the result (can rebuild faces, which breaks the tag history);
  drafting before the fuse (changes the user's model, not the engine).
- Phase-2 outline value (convex outline, so the drafted section at depth s below the hinge
  has area A + P·s + π·s², Steiner): A = 1800 − 2(64 − 16π) + 112.5π, P = 118 + 23π.

## Result
- Built: `draft` adds the tangent chain of the picked faces (walls along the pull) to
  `BRepOffsetAPI_DraftAngle` itself, curved faces first.
- Numbers: reproducer 17008.3708 (analytic 17008.37078), ModelMania 2024 Phase 2 outline
  18939.0987 (analytic 18939.09874); both valid, one solid. Existing draft checks and
  25/25 evals unchanged.
- Known limits: tangent neighbours that are not walls along the pull (a fillet to the top)
  still go through OCCT's own propagation; draft before fillets stays the advice.
