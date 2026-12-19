---
id: T124
title: Select edges by convexity, and the mixed-loop fillet hint uses it
status: done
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
  says that smooth edges are in neither set. A non-boolean value is an error at the
  argument. `faces(concave=true)` is an error that says faces have no convexity.
- Mixed-loop hint, yoke reproducer (2018 Phase 1 without bore and pin holes):
  ```
  xb = 24 - 40 * tan(7)
  outer = polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)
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
  fails with the concave/convex split error (today, and after the change). Its hint shows
  `concave=true` and `convex=true` in its example statements and does not contain
  `created_by=cut`. Following its first statement literally,
  `a = (sel & cut.edges(concave=true)).fillet(2)`, gives a valid solid. (Today's literal
  example `(sel - cut.edges(created_by=cut)).fillet(2)` fails again with the split error.)
- Two stages with the new keys on the T086 reproducer
  ```
  u = extrude(rect(48, 40, center=true, plane=XZ).move(0, 0, 20) + circle(24, at=[0, 40], plane=XZ), 22, symmetric=true)
  hub = u + cylinder(13, 27).move(0, 0, 40)
  cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)
  sel = cut.edges(created_by=hub) - cut.edges(">Z")
  a = (sel & cut.edges(concave=true)).fillet(2)
  result = (a.edges(created_by=hub) - a.edges(">Z") - a.edges(created_by=a) & a.edges(convex=true)).fillet(2)
  ```
  give a valid solid with volume 40991.26419830257 ± 1e-6 relative (oracle: build123d, the
  same two edge sets, from T086: hub/arm junction first, then the 2 hub/arch splines).
- Existing T086/T087 checks stay green; the spec lists the keys in the `edges(...)` filter
  list.

## Research
- Kernel: `Kernel::edge_concavity` (T086) gives `Some(Convex)`, `Some(Concave)` or `None`
  per edge index (OCCT `ChFi3d::DefineConnectType`, angular tolerance 1e-6, on the two faces
  of the edge). `None`: smooth (tangent) edges, edges with one face, degenerated edges, and
  edges where OCCT throws. That is exactly "in neither set".
- Approach: `Filter::Convexity(Concavity)` in `cad-core::select`. `select`/`select_one` get
  the per-edge convexity as an optional slice; `cad-lang` computes it only when a step
  needs it (one kernel call per selector call, no cost for other selectors). Faces with
  `concave=` / `convex=` are an error (faces have no convexity).
- `concave=false`: rejected as a complement filter (it would silently include smooth
  edges, so `concave=false` ≠ `convex=true`); an error that names the other key is clearer.
- No-match message: the existing trace ("after concave=true: 0") plus one sentence that the
  edges before the step have no concave (convex) edge, and that smooth edges count as
  neither.
- Hint: the old example `(sel - part.edges(created_by=cut))` assumed that the cut made every
  convex edge. Yoke reproducer (criteria): the arm side edges (made by `arms`/`side`) are
  convex too and meet the concave junction, so the literal example fails with the same
  error. New example: `a = (<selection> & <part>.edges(concave=true)).fillet(r)`, then
  `<the same selection made on a> & a.edges(convex=true) - a.edges(created_by=a)`.
  The part name comes from `name_of` (the variable that holds the part).
- Rejected: auto-staging inside one `fillet` (contradicts the T086 criterion that the
  mixed selection fails with the split error).
- Selections tried for the hint check: on the T086 reproducer every mixed selection whose
  convex edges are not made by `cut` either works in one go (all edges minus top/bottom) or
  the old hint also works (hub edges + R24 arch circles); the yoke's rounded, tapered side
  ends make the arm side edges meet the junction, so only the yoke shows the defect.

## Result
- Built: `Filter::Convexity` in `cad-core::select` (`select`/`select_one` take the per-edge
  convexity slice); `concave=true` / `convex=true` keys in `cad-lang`, computed with one
  `edge_concavity` call only when a step needs it. Errors: `=false` (names the other key and
  the smooth-edge case), non-boolean value, keys on faces; no-match message says there are
  no concave (convex) edges.
- Mixed-loop hint: `a = (<your selection> & <part>.edges(concave=true)).fillet(r)`, then
  `(<the same selection on a> - a.edges(created_by=a) & a.edges(convex=true)).fillet(r)`;
  the part name comes from the variable that holds it.
- Checks: 10 tests (`edge_convexity.rs`); T086 reproducer two stages with the keys
  40991.256 (oracle GK) within 1e-6. Spec (`grammar/cad.ebnf`) lists the keys.
- Limits: the yoke's second stage still meets the T087 tangent-contact error (its own hint
  then gives the order). An edge whose convexity changes along its length is classified by
  OCCT's `DefineConnectType` at one point.
