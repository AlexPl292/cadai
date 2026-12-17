---
id: T006
title: Edge features - fillet and chamfer on selected edges
status: done
priority: 7
depends: [T005, T007]
---

## Goal
The core mechanical CAD features, driven from the language. This task is the first part: fillet and
chamfer on edges picked by the T007 selectors. Profiles, extrude, revolve, shell and hole are
T017, T018, T019.

## Acceptance criteria
- Kernel: `fillet(shape, edges, radius, tag)` and `chamfer(shape, edges, distance, tag)` on edges
  given as indices into `Kernel::edges`. Results are validated. Faces created by the feature
  carry `tag`; tags of the other faces and edges survive.
- Language: `fillet(part, edges, r)` / `chamfer(part, edges, d)`, also as methods
  `part.fillet(part.edges("|Z"), 3)` and `part.edges("|Z").fillet(3)`. Faces created by a
  feature are selectable with `created_by=<statement name>`.
- Each feature has a golden eval part with oracle values (`filleted_plate`, `chamfered_block`).
- Failure of fillet/chamfer gives a clear error naming the feature (statement) and the selected
  edges, and nothing is kept (the input shape is unchanged; the program gives an error, no model).
- Invalid input is an error, not a panic: no edges, an index out of range, radius/distance ≤ 0
  or not finite, a face selection or a selection of another part.

## Research

### Original scope and split
The original T006 (profiles on planes and faces, extrude blind/through/symmetric, revolve, fillet,
chamfer, shell, hole, one eval per feature) is too big for one iteration. Split:
- T006 (this): fillet + chamfer. They need only the existing selectors and no new value types.
- T017: 2D profiles + extrude. T018: revolve. T019: shell + hole.

### Approach
- OCCT `BRepFilletAPI_MakeFillet` / `BRepFilletAPI_MakeChamfer` (`Add(r, edge)`, symmetric
  `Add(d, edge)`). build123d uses the same classes, so the oracle is comparable but still
  independent (different code path to select the edges, its own OCCT build).
- Edges are passed as indices into the `Kernel::edges` list (non-degenerated edges in
  `TopExp::MapShapes` order). The selector already returns these indices.
- Tags: the kernel history (`Modified`, `IsDeleted`) moves old tags, as for booleans.
  `Generated(edge)` and `Generated(vertex)` of the selected edges give the new faces; they and
  their edges get `tag` (the statement name), so `created_by=<stmt>` selects the fillet faces.
- Failure: OCCT throws `StdFail_NotDone` or leaves `IsDone() == false` when the radius is too
  large for the adjacent faces. The kernel turns this into `Err` with a hint (smaller radius,
  fewer edges). An invalid result is rejected by the usual `BRepCheck_Analyzer` check.
- Language: a selection value remembers the shape it came from (`Rc` identity). Then
  `part.edges(...).fillet(r)` works (CadQuery style, LLMs know it), and a selection of another
  part is a clear error instead of wrong indices.
- Error text: "`fillet` in `<stmt>` failed on N edges [line (len 10) at (0, 0, 5), ...]: <kernel>".
  At most 6 edges listed, then "and K more".
- Rollback: shapes are immutable values; a failed feature leaves its input unchanged and the
  evaluator returns `Err` without a model. Document-level transactions are T008.

### Rejected
- Fillet by face selection (fillet all edges of a face): ambiguous for an LLM; it can write
  `part.edges(">Z")`. The error for a face selection says this.
- Asymmetric chamfer (two distances) or distance-angle: needs a reference face; not needed by the
  first eval parts. Possible follow-up.
- Variable-radius fillet: not needed now.

### Edge cases
- Radius larger than the adjacent face allows → `Err`, never a partial result.
- Duplicate indices → deduplicated (OCCT would add the contour twice).
- Fillet of a circular edge (hole rim) works with the same call.
- Selection from `part` passed to `other.fillet(...)` → error naming both.

## Result
- Kernel: `Kernel::fillet` / `Kernel::chamfer` (BRepFilletAPI, TKFillet linked). Old tags move
  through the history; faces generated from the picked edges and their vertices, and their
  edges, get the tag. Invalid result or OCCT failure → `Err` with one hint.
- Language: `fillet(part, edges, radius)` [round], `chamfer(part, edges, distance)` [bevel];
  method forms `part.fillet(sel, r)`, `part.edges(...).fillet(r)`, `fillet(part.edges(...), r)`.
  Selection values remember their source shape (`Rc` identity).
- Checks: 17 in the test commit + 4 from review; evals 5/5 (`filleted_plate` V = 8800 + 72π,
  `chamfered_block` V = 5810.667, both equal to oracle within 1e-6).
- Known limits: symmetric chamfer only; no fillet by face selection; a seam edge in the
  selection (e.g. `cylinder.edges()`) is skipped by OCCT but still counted in error texts.
