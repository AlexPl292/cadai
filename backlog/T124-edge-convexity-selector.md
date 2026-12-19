---
id: T124
title: Select edges by convexity, and the mixed-loop fillet hint uses it
status: ready
priority: 2
depends: []
---

## Goal
When one fillet mixes concave and convex edges that meet (a hub wall that meets the arms
and ends at a slot arch), cadai's error (T086) lists the concave edges and hints "apply
`fillet` to the concave edges first: your selection minus the convex edges, e.g.
`(sel - part.edges(created_by=cut)).fillet(2)`". The example only works when every convex
edge was made by the cut. In a dry run of ModelMania 2018 Phase 1 (yoke, "R2 everywhere",
selection = all edges minus bores and the top) the convex edges also come from the arms,
so the literal hint fails again with the same error; the agent must build the concave set
by hand from tags. The kernel already classifies edges (`Kernel::edge_concavity`), but the
language cannot select by it. A selector key closes the gap and gives the hint an example
that always isolates the listed edges.

## Acceptance criteria
- `edges(...)` accepts `concave=true` and `convex=true` (filters like `min_z=`; combine with
  others). A sharp edge whose two faces meet at an inner corner is concave, at an outer
  corner convex. Smooth (tangent) edges and edges with one face are in neither set.
- L-profile prism `extrude(polygon([[0,0],[20,0],[20,10],[10,10],[10,20],[0,20]]), 5)`
  (18 edges): `edges(concave=true)` has 1 edge (the vertical edge at (10, 10)),
  `edges(convex=true)` has 17 (count from the profile: 6 vertical + 12 rim edges, only the
  inner vertical corner is concave).
- `box(10, 10, 10)` with one vertical edge rounded R2 (15 edges: 11 box edges, 2 arcs of
  the round, 2 tangent lines where the round meets the walls): `edges(convex=true)` has 13
  (11 + 2 arcs); the part has no concave edge; the 2 tangent lines are in neither set.
- `box(10,10,10).edges(concave=true)` is an error (no match, existing "at least 1 match"
  rule) whose message says that the part has no concave edges.
- `concave=false` or `convex=false` is an error with a hint that names the other key and
  says that smooth edges are in neither set. A non-boolean value is an error at the value.
- T086 hint: on the T086 reproducer
  ```
  u = extrude(rect(48, 40, center=true, plane=XZ).move(0, 0, 20) + circle(24, at=[0, 40], plane=XZ), 22, symmetric=true)
  hub = u + cylinder(13, 27).move(0, 0, 40)
  cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)
  ```
  with the selection `sel = cut.edges() - cut.edges(">Z") - cut.edges(min_z=-0.01, max_z=0.01)`
  and `sel.fillet(2)` (if this selection does not give the concave/convex split error,
  pick a selection that does and that holds convex edges not made by `cut`; write it in
  Research), the hint shows `concave=true` and `convex=true` in its example statements.
  Following the hint literally (first statement `(sel & cut.edges(concave=true)).fillet(2)`,
  second statement with `convex=true` on the new part) gives a valid solid, or its next
  error is not the concave/convex split error. If the two statements give a solid, its
  volume matches an oracle (build123d, the same two stages, GK volume) to 1e-6 relative.
- Existing T086/T087 checks stay green; the spec lists the keys in the `edges(...)` filter
  list.

## Research

## Result
