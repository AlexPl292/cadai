---
id: T074
title: Fillet and shell errors name a tangent contact
status: in-progress
priority: 3
depends: []
---

## Goal
A boss that is tangent to a face of the part (a Ø26 cross tube whose top line lies in the
top face, drawing dimension "(13)" from the top to its axis) makes a tangent contact: the
edges where the tube meets the walls fade to a zero angle at the top. OCCT cannot run a
fillet into such a point, at any radius, and `shell` fails there too. Today the fillet error
says "fillet the failing ones with a smaller radius" and the shell error says "try a smaller
thickness": neither can help, and an agent loops on radii. A move of the boss by 0.001 mm
off the tangency makes both work (volume change below 1e-4 %). Found in a dry run of
ModelMania 2011 Phase 1 (pipe connector): with that move and a cavity cut instead of
`shell`, the model gives 29445.8 mm³ vs the official 29445.03.

## Acceptance criteria
- Reproducer A (language test):
  ```
  c = 30
  yc = sqrt(60 * 60 - c * c)
  tx = c * 40 / 60
  ty = yc * 20 / 60
  outline = polyline([[tx, ty], arc([c + 20, 0], [tx, -ty]), arc([0, -(yc - 40)], [-tx, -ty]), arc([-c - 20, 0], [-tx, ty]), arc([0, yc - 40], [tx, ty])])
  body = extrude(outline, 30)
  tube = cylinder(13, 40).rotate(-90, X).move(0, -20, 17)
  joined = body + tube
  f = (joined.edges(created_by=tube) & joined.edges(created_by=body)).fillet(3)
  ```
  `f` is an error at `fillet`. The message says that the edges reach a tangent contact
  (contains "tangent") and gives its place (a point with z = 30 within 0.01). The hint says
  that no radius helps there and names the fix: move the feature off the tangency (e.g. by
  0.001) or build it so the faces cross. The hint does not suggest a smaller radius.
- Reproducer B: as A, with `body = extrude(outline, 30).edges(">Z").fillet(6)` before the
  tube (the faded edges are then the tube/R6 edges next to the selected wall edges). Same
  error content as A.
- Following the hint works: A with the tube at z = 16.999 evaluates to a valid solid; its
  volume matches the build123d oracle of the same construction (fillet of the two
  intersection edges, R3) within 1e-6 relative.
- Shell: `joined.shell(joined.faces("<Z"), 3)` with the tube of A (z = 17, no fillet) is an
  error whose message contains "tangent" and the place of the contact, and whose hint names
  the move off the tangency and the cavity cut (`part - extrude(outline.offset2d(-t), h - t)`).
- No false alarm: an existing fillet failure without a tangent contact (the T065 clamp
  fixture, a too-large radius on a box edge) keeps its message without the word "tangent".
- The culprit message says "The other edges work alone." only when other selected edges
  exist (today it says it after naming every selected edge).
- `cad spec` and the modeling skill state the rule in one sentence each.

## Research

## Result
