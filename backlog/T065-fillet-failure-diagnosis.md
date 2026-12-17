---
id: T065
title: Fillet and chamfer name the edges that fail
status: ready
priority: 3
depends: []
---

## Goal
Most ModelMania drawings say "all fillets R2" or "R2 TYP ALL RED EDGES". An agent then fillets
many edges in one call. A dry run of a 2023-like clamp (ring, arm, ear, window, counterbored
holes, 101 edges) showed: `edges().fillet(2)` fails with "BRepFilletAPI_MakeFillet did not
finish ... Try a smaller radius or fewer edges" and lists the first 6 of 101 edges. Every
group by `created_by` fails the same way. A per-edge probe found 13 edges that fail alone,
but most of them are seam edges (the closing line of a cylinder face) and smooth joins (a line
tangent to an arc). OCCT skips those inside a batch, but a selection of only such an edge fails
with "There are no suitable edges ... The radius is likely too large" — a wrong hint. The agent
cannot find the real culprits without a per-edge loop by hand.

## Acceptance criteria
- Seam edges (an edge that bounds the same face on both sides) and smooth edges (the two faces
  meet tangent along the edge, G1) are dropped from a `fillet`/`chamfer` selection before the
  kernel call. A selection with other edges works as before.
  - Check: plate 40×40×10 with a through hole Ø6 (`hole`): `edges(created_by=<hole>)` filleted
    0.5 succeeds; the volume equals the volume with only the two circle edges filleted
    (same model, selection `"%CIRCLE"`), to 1e-9 relative.
- A selection that has only seam or smooth edges is an error at the selector call position:
  it says the edge is a seam / a smooth join with no corner to round, and the hint says to
  select the sharp edges next to it. Not "radius too large".
  - Checks: the seam line of that hole alone; the tangent line between a box face and a
    `fillet` face of the same box.
- When the kernel fails on a selection of N > 1 sharp edges, cadai tries each edge alone with
  the same radius (bounded: at most 200 edges, documented). The error then lists every edge that
  fails alone (kind, length, centre, tags), and the hint says to fillet the others first and
  these with a smaller radius or after the others. If every edge works alone, the error says
  that the edges fail only together and suggests filleting them in groups (e.g. by
  `created_by`).
  - Check: a part where one edge in a selection cannot take the radius (e.g. a 2 mm step edge
    in a selection with radius 3 together with long box edges): the error names that edge
    (its centre), and does not name the good edges.
- No change to the result of any fillet that succeeds today: all golden evals unchanged.
- The modeling skill and `references/errors.md` describe the new error.

## Research

## Result
