---
id: T084
title: Draft of a curved end face that a boolean split in two
status: done
priority: 3
depends: []
---

## Goal
ModelMania 2019 Phase 2 rounds the drafted ends of a bracket to R30 in plan view. The
natural model intersects the bracket body (70 long) with a plan extrusion whose R30 arcs
touch the old end planes at x = ±35. The boolean then leaves each R30 end face split in
two along the tangent line (x = ±35, y = 0), and the 5° draft of the end faces fails with
"OCCT could not rebuild the part". Raw OCCT shows the same failure on the unmerged boolean
result and a valid draft after `ShapeUpgrade_UnifySameDomain` merges the halves. An agent
can only get around it by drafting the tool before the boolean. Found in a dry run of
ModelMania 2019 Phase 2.

## Acceptance criteria
- Reproducer (language test):
  ```
  sec = hull([circle(8, plane=YZ), [-12, 22], [12, 22]])
  body = extrude(move(sec, -35, 0, 0), 70)
  plan = (circle(30, at=[5, 0]) + rect(40, 60, center=true).move(-15, 0, 0)) & (circle(30, at=[-5, 0]) + rect(40, 60, center=true).move(15, 0, 0))
  b0 = body & extrude(plan, 40).move(0, 0, -10)
  dr = b0.faces(type="cylinder", radius=30).draft(5, plane(origin=[0, 0, 22], normal=[0, 0, -1]))
  ```
  `dr` is a valid solid. Its volume matches a build123d oracle of the same construction
  within 1e-6 relative. Its bbox x is -35..35 within 1e-6 (the neutral plane holds the top
  edge, the ends lean in below it).
- The drafted ends are 2 cone faces in `dr` (one per end, no leftover cylinder r30 face).
- No regression: the existing draft checks (T054, T079, T081) stay green.

## Research
- Cause: the split edge (x = ±35, y = 0) is a tangent line of the r30 tool face and the old
  end plane. `boolean_shapes` runs `UnifySameDomain`, which merges the halves into a valid
  solid, but rejects the merge: its volume check allowed 1e-9 relative, and the fixed-order
  `BRepGProp` volume differs by 1.86e-7 between split and merged faces (5e-9 with eps 1e-9).
  The result fell back to the unmerged General Fuse shape.
- Raw OCCT confirms: draft of the 4 halves on the GF result fails; draft of the 2 merged
  faces is valid (V 36190.6667).
- Chosen: bound 1e-5 relative. The guard exists for T072: a merge that drops a face
  (28804.8 instead of 29600.3, 2.7 %). 1e-5 is 50× the noise and far below that.
- Rejected: unify the picked faces inside `draft` (leaves split faces for fillets and
  selectors); Gauss-Kronrod volume with the tight bound (cost on every boolean).

## Result
- Built: boolean face merge accepted within 1e-5 relative volume (`shim.cpp`).
- Reproducer: valid, 2 cones, V matches the build123d oracle 36190.66673741573 within 1e-6.
- ModelMania 2019 Phase 2 dry run (`/tmp`, not committed) now works as written: 16270.0 mm³
  (no official answer; the tool-drafted workaround gave 16269.8).
- Known limit: a face merge that changes the volume by less than 1e-5 relative is accepted.
