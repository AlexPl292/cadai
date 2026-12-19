---
id: T142
title: Selection echo - show what a selector picked
status: ready
priority: 3
depends: []
---

## Goal
Wrong fillet/chamfer edges are a top LLM failure (`docs/research-complaints.md`, opportunity 6:
build123d #1011, FreeCAD #20071): the agent cannot see what its selector picked, and tangent
propagation silently adds edges. Echo every selection in the eval observation, compactly.

## Acceptance criteria
- For each feature that takes a selection (fillet, chamfer, shell, draft, pocket on face, ...),
  the observation lists: count of picked edges/faces, count added by tangent propagation, and a
  short location summary (e.g. "4 edges, z=10, around x∈[0,40] y∈[0,20]"), within a token budget
  per feature (set it in the test).
- Empty selection is an error (if not already), with the nearest candidates named.
- Checks: fillet on `edges("|Z")` of a box → "4 edges"; a tangent chain adds edges → the count of
  added edges is shown; budget test for the observation size.

## Research
(empty)

## Result
(empty)
