---
id: T129
title: The sliver-face fillet error does not blame a narrow face when its chain fails for a split
status: in-progress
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
Filled in phase 2. Ideas: limit the edges along a sliver to the convexity of the edges on
the face; or run the concave/convex split diagnosis before the sliver diagnosis.

## Result
Filled when closing.
