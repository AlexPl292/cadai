---
id: T079
title: Draft the side walls of a fused part
status: in-progress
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
- Chosen: when the draft result is invalid, run `BRepLib::SameParameter` on it (in place, so
  the draft history and tags stay) and accept it only if it is valid and its largest
  tolerance stays ≤ 1e-5. Otherwise the old error.
- Rejected: `ShapeFix_Shape` on the result (can rebuild faces, which breaks the tag history);
  drafting before the fuse (changes the user's model, not the engine).
- Phase-2 outline value (convex outline, so the drafted section at depth s below the hinge
  has area A + P·s + π·s², Steiner): A = 1800 − 2(64 − 16π) + 112.5π, P = 118 + 23π.

## Result
Filled when closing.
