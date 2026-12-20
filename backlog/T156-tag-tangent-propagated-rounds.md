---
id: T156
title: Tag the round faces of tangent-propagated fillet edges
status: done
priority: 3
depends: []
---

## Goal
A fillet runs on along edges that continue the selected ones tangentially. The faces it makes
on those added edges do not carry the statement's tag: `created_by=<stmt>` and the feature
summary miss them. Found in T142:
`p = rect(40, 20).fillet2d(5).extrude(10)` then `r = p.fillet(p.edge(">Z", ">Y"), 1)` makes
8 round faces (4 cylinder + 4 torus) but the observation reads `features: p 10, r 1`;
`r = p.fillet(p.edges(">Z"), 1)` (all 8 edges picked) reads `r 8`.

## Acceptance criteria
- The example above with one picked edge gives `r 8` in the feature summary, and
  `r.faces(created_by=r)` selects 8 faces (analytic: one round face per edge of the closed G1
  loop of 4 lines and 4 arcs).
- Same for `chamfer` (8 faces).
- A fillet without propagation keeps its count (box `|Z` edges: 4 faces).

## Research
- Cause: `finish_edge_feature` (`shim.cpp`) tags only `Generated()` of the picked edges and
  their vertices. OCCT adds the tangent edges to the contour inside `Add`, so they are not in
  `picked`.
- Approach: after `Build`, walk the maker's contours (`NbContours`, `NbEdges(i)`, `Edge(i, j)`,
  on `BRepFilletAPI_LocalOperation`, so fillet and chamfer both have them) and tag
  `Generated()` of every contour edge and its vertices.
- Rejected: repeat `chain_from` (language side) in the kernel — duplicates OCCT's own
  propagation and can disagree with it.
- Edge cases: the `corner_fillet` fallback path builds its own result and tags (unchanged);
  a box `|Z` fillet has 4 one-edge contours (count stays 4).

## Result
- `finish_edge_feature` (`shim.cpp`) tags `Generated()` of every contour edge
  (`NbContours`/`NbEdges`/`Edge`) and its vertices, not only of the picked edges.
- Rounded-rect top loop, one picked edge: fillet tags 8 faces (4 cylinder + 4 torus), chamfer 8;
  feature summary `r 8`. Box `|Z` fillet stays at 4.
- Known limit: the `corner_fillet` fallback keeps its own tagging (not changed).
