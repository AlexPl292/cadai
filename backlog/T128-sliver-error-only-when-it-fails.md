---
id: T128
title: The sliver-face fillet error names a narrow face only when its edges fail
status: done
priority: 1
depends: []
---

## Goal
When a fillet fails, cadai looks for narrow faces ("sliver faces", width = 2 · area /
perimeter below half the radius) along the selected edge chains. If it finds one and a
smaller radius fails too, it reports the sliver and hints "Move the cut wall ... No
radius helps here". It does not check that the edges along the sliver are the ones that
fail. A narrow face is normal where a profile round (`fillet2d`) bridges a shallow kink:
the round of a 7° kink with radius 5 is 0.6 wide. Such a face does not block a fillet:
the edge chains across it round fine. But when the same selection also fails for
another reason (here: a concave/convex split at the hub), the error blames the narrow
face, tells the agent to move a cut wall that does not exist, and hides the real
diagnosis.

Found in a dry run of ModelMania 2018 Phase 2: after the T127 way out (round the profile
kink with `fillet2d`), "R2 on every edge" gave the sliver error. The outline edges across
the round, alone, rounded fine; the real fault was the concave/convex split.

Reproducer (mirror-symmetric in x; sliver faces at (±23.99, 0, 40.02), width 0.666):

```
xb = 24 - 40 * tan(7)
outer0 = polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)
outer = outer0.fillet2d(5, at=[[24, 40], [-24, 40]])
yt = 10 * cos(2)
zt = 10 - 10 * sin(2)
ytop = yt + (70 - zt) * tan(2)
side = extrude(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), 60, symmetric=true)
arms = extrude(outer, 40, symmetric=true) & side
hub = arms + cylinder(13, 27).move(0, 0, 40)
cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)
sel = cut.edges() - cut.edges(">Z")
result = sel.fillet(2)
```

Today: "the selected edges run along a sliver face (cylinder, area 15.1814, width about
0.666) at (23.9867, 0, 40.021) ... Move the cut wall ...".

## Acceptance criteria
- Reproducer: `sel.fillet(2)` is an error at `fillet`. The message and the hint do not
  contain "sliver" and do not contain "cut wall".
- Reproducer: the error is the concave/convex split diagnosis (the message contains
  "cannot change from concave to convex"), the one the same selection gets on the part
  without the kink rounds.
- Reproducer: the edges along the narrow faces round alone:
  `(sel & cut.edges(created_by=side) & cut.edges(created_by=arms) - cut.edges(created_by=hub)).fillet(2)`
  is a valid single solid (regression guard; it works on the base).
- The existing sliver-face checks (a cut wall that grazes a profile fillet; a sliver made
  by an earlier fillet) still give their sliver errors, unchanged.

## Research
- The sliver branch of the fillet/chamfer diagnosis (`eval.rs`, after the contact and flush
  junction checks) fires when any face along a selected tangent chain is narrower than
  size / 2 and the whole selection fails with size / 10. It never tries the edges along
  the sliver alone.
- Chosen: each sliver keeps the selected edges whose tangent chains reach its face
  (`Sliver::along`, `chain_from` on the face's chain edges). The sliver is reported only
  if those edges fail alone with the size and with a tenth of it (same rule as the whole
  selection). When they are the whole selection, no extra try is needed. Results are
  cached per edge set (4 mirror slivers in the reproducer share 2 sets).
- Rejected: skip slivers made by `fillet2d` (tag check): a grazing cut wall can also
  leave a narrow strip of a profile round, which is the T096 case; the failure test is
  general. Rejected: raise the width bound: the 0.6 face is narrow by any measure.
- Edge cases: chamfer uses the same path (the try calls `chamfer`). A sliver whose edges
  work alone falls through to the next diagnoses (here the concave/convex split).

## Result
- `Sliver::along`: the selected edges in the tangent chains through the face. The sliver
  error fires only if they fail alone with the size and with size / 10 (cached per edge
  set; no extra try when they are the whole selection). Fillet and chamfer.
- Reproducer: the error is now the concave/convex split diagnosis; the edges along the
  narrow faces round alone (guard). Existing sliver checks (`sliver_fillet.rs`,
  `sliver_from_fillet.rs`) unchanged and green. Gate green, 25/25 evals.
- Known limit: when the tangent chains through the narrow face continue into concave
  edges (yoke with side pockets, ModelMania 2018 P2), the edge set fails for the split and
  the sliver is still blamed → T129 (1st split of this goal).
