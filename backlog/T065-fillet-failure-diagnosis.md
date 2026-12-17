---
id: T065
title: Fillet and chamfer name the edges that fail
status: done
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
- Probe on the clamp: 13 of 101 edges fail alone. Hole seams (`e23`, `e41`, `e86`, `e89`),
  tangent joins of the ear and arm outlines (`e2`, `e4`, `e28`, `e31`, ...), plus a spline
  intersection edge and one ring circle. Inside a batch OCCT skips seams and tangent edges
  itself (all-edges R0.5 on a holed plate works; `cylinder.edges().fillet(1)` works); alone
  they fail with "There are no suitable edges", which cadai turned into "radius too large".
- Classification in the kernel (`Kernel::edge_joins`): map edge → faces
  (`TopExp::MapShapesAndAncestors`); seam = the edge is closed on one face
  (`BRep_Tool::IsClosed(edge, face)`) and has no second distinct face; smooth =
  `BRepLib::ContinuityOfFaces(edge, f1, f2, tol) >= GeomAbs_G1`. Angle tolerance 1e-5 rad:
  hull and fillet tangencies are exact to ~1e-12, and a crease below 0.0006° has no corner
  to round anyway.
- Rejected: `BRepLib::EncodeRegularity` (writes flags into the shared `TShape`, cadai shapes
  are immutable values); classifying by normals sampled in Rust (needs pcurves over FFI).
- Probe on failure: in the language layer, with the kernel `fillet`/`chamfer` on one edge
  each. Bound 200 edges (each probe ~ms; the clamp has 101). Edge order as selected.
- Two checks pass before the implementation by design (guards): a selection with seams or
  smooth edges next to sharp ones already works, because OCCT skips them; the checks keep
  it that way once cadai filters them.

## Result
- `Kernel::edge_joins` (Sharp / Seam / Smooth). `fillet`/`chamfer` drop seams and smooth
  edges; only such edges → error at the selection, naming seam / smooth (tangent).
- Kernel failure on N > 1 sharp edges → each edge tried alone (≤ 200, else the message says
  so). The error lists every edge that fails alone with its tags, or says the edges fail
  only together and suggests groups.
- Clamp dry run: `edges().fillet(2)` now says 2 of 90 sharp edges fail alone (a spline
  intersection edge, one ring circle), in 1.3 s.
- Checks: 3 kernel + 7 language (2 guards). Review: 2 major + 3 minor, all fixed (list capped
  at 6 and without tags → review check f60258b; doc comment moved; bound note; include order).
- Limit: the probe uses the same radius; it does not suggest the largest radius that fits.
