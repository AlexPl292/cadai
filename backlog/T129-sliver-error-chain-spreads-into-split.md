---
id: T129
title: The sliver-face fillet error does not blame a narrow face when its chain fails for a split
status: done
priority: 1
depends: [T128]
---

## Goal
The sliver-face fillet error reports a narrow face only when the selected edges along it
fail alone (with the size and a tenth of it). "Along it" means every selected edge in the
tangent chains through the face. On a yoke with side pockets these chains continue
tangentially from the convex outline into the concave hub edges, so the edge set fails for
the concave/convex split, and the error still blames the 0.6-wide profile round at the
7° kink and says "move the cut wall". The convex edges along the narrow faces round fine
together. Found in the ModelMania 2018 Phase 2 dry run (T128 plan).

Reproducer (sliver faces at (±23.99, ±8.55, 40.02), width 0.604):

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
front = rect(80, 90, center=true, plane=XZ).move(0, 0, 40) - offset2d(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 5) - rect(36, 40, center=true, plane=XZ).move(0, 0, 65)
sp = offset2d(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), -5) & rect(40, 50, center=true, plane=YZ).move(0, 0, 45)
tool = extrude(front, 30, symmetric=true) & extrude(sp, 60, symmetric=true)
pk = cut - tool
sel = pk.edges() - pk.edges(">Z")
result = sel.fillet(2)
```

## Acceptance criteria
- Reproducer: `sel.fillet(2)` is an error at `fillet`; the message and the hint do not
  contain "sliver" or "cut wall".
- Reproducer: the convex edges along the narrow faces round together (regression guard,
  valid single solid on the T128 close):
  `(sel & pk.edges(created_by=tool) & pk.edges(convex=true) + (sel & pk.edges(created_by=side) & pk.edges(created_by=arms) - pk.edges(created_by=hub))).fillet(2)`.
- The T128 checks (`sliver_cause.rs`) and the existing sliver-face checks still pass.

## Research
- Tried first: stop the chain along a sliver at edges of the other convexity. The `along`
  sets became convex-only (11 edges: outline + part of a pocket rim) but still failed: the
  partial rim ends at sharp pocket corners. So a narrower `along` set does not prove the
  sliver is the cause. Rejected.
- `sel.fillet(0.2)` on the reproducer already gives the split diagnosis (no slivers below
  width 0.1), and the concave edges round alone. The split is a structural fact: one fillet
  cannot change from concave to convex.
- Chosen: compute the split (concave and convex selected edges meet, the concave ones round
  alone) once, lazily. When slivers were found and the split applies, drop the slivers. The
  split error itself stays in its place (after "two radii apart" and overlapping fillets).
- Rejected (review finding): move the whole split check before the sliver check. It then
  also ran before the "twice the radius → `full_round`" diagnosis and gave a false cause on
  a rib 4 wide rounded R2.

## Result
- The sliver diagnosis is skipped when the selection has a concave/convex split whose
  concave edges round alone. The split is computed once (`OnceCell`) and shared with the
  split error, which keeps its place in the diagnosis order.
- Reproducer: the error is now the concave/convex split diagnosis; no "sliver" or "cut
  wall". Guard (convex edges along the narrow faces) valid, 1 solid. Rib review check keeps
  the full-round hint. T128 and earlier sliver checks unchanged and green.
- Known limit: a part with a real sliver and a split in the same selection now gets the
  split error first; the sliver error comes in the convex stage.
