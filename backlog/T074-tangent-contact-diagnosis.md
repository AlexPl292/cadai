---
id: T074
title: Fillet and shell errors name a tangent contact
status: done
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
- At the contact the tube meets the R40 wall at 90°; the singular point is a vertex where
  the tube and the top face (or the R6 rim at its top) touch with the same normal and share
  no edge. So the detector works on vertices, not on edge angles.
- Detector (`tangent_contacts`, shim.cpp): per vertex, the faces at it with their outward
  normals; faces joined by a smooth (G1) edge at the vertex form one group (ordinary corners
  where fillets meet tangent walls); a contact is two faces of different groups with normals
  within 1e-3 rad.
- Relevance for a fillet: the contact is at an end of a selected edge or of an edge that
  continues one tangentially (OCCT fillets run along such chains). Causality: the batch also
  fails at a tenth of the size (rejected: always blaming the contact; a loft square→circle
  has real fading edges, yet fillet(1) works there).
- Rejected: an automatic 0.001 nudge (a silent geometry change); C++ edge-angle sampling
  (misses the vertex case).
- Found while testing: OCCT's fillet gave different results on the nudged tube when two
  fillets ran at once in one process (cargo test threads), about 1 in 6 runs. A process-wide
  mutex around fillet/chamfer made 40/40 runs equal.

## Result
- `Kernel::tangent_contacts`; fillet/chamfer and shell errors name the contact points when
  they are the cause, with the hint to move the boss off by 0.001 (shell also: cavity cut via
  `offset2d`). The culprit text drops "The other edges work alone." when no other edges exist.
- Checks: 8 language tests (2 review checks); oracle `crates/cad-lang/tests/oracle/
  tangent_tube_nudged.py` 102008.07171099137 (cadai within 1e-6).
- ModelMania 2011 Phase 1 with the nudge and a cavity cut: 29445.8 mm³ vs official 29445.03.
- Limits: a contact inside an edge (not at a vertex) is not detected. Shell blames contacts
  anywhere on the part when a tenth of the thickness also fails (e.g. a square→circle loft,
  where the move hint does not apply; the cavity hint does). Fillet/chamfer are serialized
  per process.
