---
id: T127
title: A closed rim fillet that fails at a shallow kink names the kink and the way out
status: done
priority: 2
depends: []
---

## Goal
OCCT (7.9.3 and 8.0.1) cannot round a closed pocket rim where the rim crosses a shallow
convex kink of the part's outer surface: a tapered plane that meets an arc face at
7–15°. The result has an edge with a tolerance of about 5 (the stripes of the round
meet at the wrong place), and cadai rejects it. The engine fix is blocked
(see T125). Today the error lists the two arc edges as "fail with radius 2" and hints to
leave them out. That hint is wrong: the rim is a closed loop, and an open part of it
fails too. Every smaller radius fails too. The way out that works is to round the kink
before the pocket (a 2D fillet of the profile corner). The error must say so.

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

## Acceptance criteria
- The reproducer is an error at the `fillet` call. The message says that the rim
  crosses a corner where two faces of the part meet at a small angle (it gives the
  angle, about 7°, and the point (−24, ±6, 40) or the edge there). It also says that the
  rounds of the rim cannot meet at that corner. The hint says to round that corner
  first: in the 2D profile (`fillet2d(..., at=[...])` with the corner's plane
  coordinates) or with a `fillet` of the kink edge before the pocket. It does not
  advise to leave edges out or to use a smaller radius.
- The same profile with `outer.fillet2d(5, at=[[24, 40], [-24, 40]])` gives a valid
  solid. Its volume is within 1e-4 relative of 49415.62642962391 (oracle OCP 8.0.1 on
  cadai's STEP export of `p` for that profile, build123d `fillet` of the 16 rim edges,
  `BRepGProp::VolumeProperties` eps 1e-9; largest tolerance 1e-4). The tolerance is
  1e-4 because the oracle's two mirror sides differ by 7.8e-6 relative.
- No false alarm: the same reproducer with `tan(25)` (kink 25°, rounds fine today)
  still gives a valid solid; with `tan(0)` (no kink) too.
- Every existing fillet diagnosis check stays green.

## Research
- Geometry: the arc through (24, 40), (0, 64), (−24, 40) has centre (0, 40), radius 24,
  so its tangent at (±24, 40) is vertical: the kink equals the taper angle (7°).
- Today's path: the error reaches the last branch of the fillet diagnosis ("these fail
  with radius 2 ... leave the failing edges out ... smaller radius"). The −x arc edges
  fail alone; the +x arc edges fail alone but work with their neighbours.
- Approach: new kernel query `edge_bends` (angle between the outward face normals at the
  middle of each edge). After the per-edge probes, for a fillet: an unselected convex
  edge with a bend of 5°–20° whose end is shared by two selected edges, one of them
  failing (or any, if no edge fails alone), is a shallow kink. The range comes from
  T125: 0–4° and 25° work, 7°, 10°, 15° fail. The hint gives the profile corner in plane
  coordinates when the kink edge runs along an axis (Y → XZ (x, z), Z → XY (x, y),
  X → YZ (y, z), the build123d plane axes cadai uses), else a placeholder.
- Placed after the per-edge probes: the earlier diagnoses (overlap, narrow side wall,
  round end walls) catch other causes first. It runs before the ledge check and the
  generic "these fail" error.
- A kink counts only if the connected selected edges through it (its rim) fail as one
  fillet (review finding: the +x rim rounds alone, so its kinks are no cause).
- Rejected: detect from the rim being closed (the open part of the rim fails too);
  per-vertex bend (the kink edge of an extrusion has a constant bend; the middle is
  enough for this check).

## Result
- Kernel: `Kernel::edge_bends` (angle between the outward face normals at the middle of
  each edge; shim `edge_bends`).
- Lang: fillet diagnosis `shallow_kinks` + `shallow_kink_error`. Reproducer message:
  "... cross a shallow convex kink of the part ... (kink 7° at (-24, -6, 40), 7° at
  (-24, 6, 40)). The rounds on the two sides of such a kink cannot meet at that corner,
  so no radius helps." Hint: `<profile>.fillet2d(5, at=[[-24, 40]])` (XZ plane
  coordinates) or a `fillet` of the kink edges before the cut.
- Checks: `crates/cad-lang/tests/rim_kink_fillet.rs` (4 tests). Way-out volume within
  1e-4 of the oracle 49415.62642962391; 0° and 25° still valid.
- Known limits: the 5°–20° band comes from one reproducer (T125); the fillet2d radius in
  the hint is 2.5 × the rim radius (works here, not proven in general); corner
  coordinates only when the kink edge runs along X, Y or Z.
