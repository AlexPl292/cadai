---
id: T149
title: Dimension checks in expect - distance between selected features
status: done
priority: 2
depends: [T135]
---

## Goal
An agent that models from a drawing checks single dimensions too: a hole spacing, a wall
thickness, a slot width. With build123d it writes extra measuring code for each. cadai has
`expect(part, volume=, mass=, bbox=, tol=)` (T135) for whole-part values; it cannot yet check
one dimension between two features. Add that, so one eval checks the drawing's key sizes
(see `docs/vision.md`, "Competitive advantage", fewer turns).

## Acceptance criteria
- A number function `distance(a, b)` (minimum distance) for faces, edges, vertices or shapes
  and their selections (`part.face("<X")`, `part.edges(type="circle")`), and, where both are
  parallel planes, their plane distance.
- `expect(value, expected, tol=...)` on a number: the same non-fatal report line as the shape
  form (measured value, expected value, difference, at the line/col of the `expect`).
- Errors: an empty or ambiguous argument, a non-number expected value; clear hint.
- Checks: analytic distances (box faces, two hole axes by pattern spacing, wall of a shell),
  pass and fail report lines, positions, errors.

## Research
Existing: `expect` (T135) in `crates/cad-lang/src/eval/checks.rs` takes a shape only; a
`Check` has `quantity`, `measured`, `expected`, relative `tol`. Selections hold face/edge
indices plus a `SubShape` per item (kind, centre, normal, axis, origin). Empty selections are
already an error of the selector (`no faces match`), before any `distance`.

Chosen approach:
- Kernel: `min_distance(a, a_part, b, b_part)` with `DistPart::{Whole, Face(i), Edge(i)}`
  (`BRepExtrema_DistShapeShape`, face/edge by the same index maps as `faces()`/`edges()`),
  and `make_vertex(point)` for points. No vertex selection exists in the language: a vertex is
  a point `[x, y, z]`.
- Language: `distance(a, b)` (also `a.distance(b)`) returns a number. Each argument is a shape,
  a selection of exactly one face or edge, or a point `[x, y, z]`. Rules (a drawing dimension):
  1. two planar faces with parallel normals → their plane distance;
  2. a hole/boss (cylinder face or circle edge) measures from its axis when the other argument
     is parallel to that axis: another non-coaxial parallel axis (hole spacing) or a planar face
     whose normal is perpendicular to the axis (centre to edge);
  3. anything else → minimum distance (coaxial cylinders: the radial gap = wall).
  Rules 1–2 use the `SubShape` data (analytic, no kernel call).
- `expect(value, expected, tol=0.001)`: first positional a number → number form. Same `Check`
  and the same report lines; quantity `distance` when the value is a `distance(...)` call,
  else `value`. Shape keywords (`volume=` ...) on a number are an error.
- Errors: a selection with several items (ambiguous: count + `face(...)`/filter hint), a wrong
  argument type, a missing argument, a non-number or missing expected value.

Rejected:
- Minimum distance only: a hole spacing of 30 with r 4 holes reads 22; the agent must subtract
  radii, the drawing gives centre distances.
- Minimum over all items of a multi-item selection: hides a wrong selection; criteria ask for
  an ambiguity error.
- A vertex selector: new selector surface for one use; a point covers it.
- Absolute `tol` for the number form: the shape form is relative; one rule for both.

Edge cases: point-point; touching faces (0; expected 0 uses the 1e-9 floor); perpendicular
planar faces (not parallel → minimum distance); coaxial cylinders; `distance` of a profile or
plane (type error).

## Result
Built:
- Kernel: `min_distance(a, DistPart, b, DistPart)` (`BRepExtrema_DistShapeShape`; face/edge
  indices as in `faces()`/`edges()`), `make_vertex(point)`.
- Language: `distance(a, b)` / `a.distance(b)` → a number. Arguments: part, one face or edge,
  point `[x, y, z]`. Parallel planar faces → plane distance; full cylinder face / full circle
  edge → from the axis (to a parallel non-coaxial axis, or a planar face parallel to the
  axis); else minimum distance. A fillet or arc (centre of mass off its axis) is no axis.
- `expect(value, expected, tol=0.001)` and `value.expect(expected)`: same `Check` and report
  lines; quantity `distance` for a `distance(...)` call, else `value`.
- Errors: several selected items (ambiguous, count + `face(...)` hint), wrong type, missing
  argument, keyword on `distance`, missing / non-number expected value, shape keywords on a
  number.
- Docs: `cad spec distance` / `cad spec expect` (EBNF "Checks"), one example line in the
  drawing skill, two lines in `grammar/examples/checks.cad`.

Checks: `crates/cad-kernel/tests/distance.rs` (6), `crates/cad-lang/tests/distance.rs` (21),
`crates/cad-cli/tests/distance_docs.rs` (3).

Known limits:
- A hole cut open by a later feature (a partial cylinder) is measured by its surface, not its
  axis.
- No vertex selector: a vertex is a point `[x, y, z]`.
- Point to a hole axis is the minimum distance to the hole wall, not to the axis.
