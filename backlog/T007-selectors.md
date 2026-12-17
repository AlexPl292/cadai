---
id: T007
title: Semantic, stable selectors (topological naming)
status: done
priority: 6
depends: [T005]
---

## Goal
Agents refer to faces and edges by meaning, and references survive edits of earlier features.

## Acceptance criteria
- Selectors: by direction (`>Z`, `top`), by surface/curve type (planar, cylindrical, circle), by creating feature (`created_by=name`), by size/position filters; combinable.
- Implemented with OCCT history (`BRepTools_History` / `BRepAlgoAPI` modified/generated) so tags propagate through operations.
- Stability test: change a dimension of an earlier feature (e.g. the radius of a cut cylinder `bore`); `edges(created_by=bore)` still selects the same logical edges (count, curve type, new radius).
- Ambiguous or empty selection → error listing what matched.

## Research
Chosen approach:
- **Tags in the kernel shape.** The C++ `Shape` holds a map sub-shape → tag list (faces and edges, keyed with `TopTools_ShapeMapHasher`, i.e. `IsSame`). `Kernel::tagged(shape, tag)` adds a tag to every face and edge. The evaluator tags every primitive with the name of the statement that creates it (`bore = cylinder(...)` → tag `bore`).
- **Propagation by OCCT history.** For each tagged sub-shape S of an operand: images = `Modified(S)`, or S itself if not `IsDeleted(S)`; for a face, also its `Generated(S)` edges (section edges of a boolean). `BRepAlgoAPI_BuilderAlgo::SimplifyResult` merges its own history into the operation history (header doc), so merged faces keep tags. `BRepBuilderAPI_Transform` (`Modified`) does the same for move/rotate. Finally the map keeps only sub-shapes present in the result.
  - History alone is not enough for a flush cutter: the result keeps the bore's own circle edge and the plate face generates nothing (review finding). So after each op an edge also gets the tags of the faces it bounds; a hole circle then carries `bore` and `plate`, flush or not.
- **Descriptors.** `Kernel::faces/edges(shape)` give one `SubShape` per face / non-degenerated edge in `TopExp::MapShapes` order: geometry kind, tags, centre of mass, area/length, radius (cylinder, sphere, circle), outward normal (planar face, honors orientation), line direction, axis (cylinder, cone, circle), bbox.
- **Selectors in `cad-core`** (pure Rust over descriptors). Filters AND-combine; extreme filters (`>Z`) apply after all others, in the given order.
  - CadQuery string subset (LLMs know it): `>X <X` (max/min centre along axis, tol 1e-6), `+Z -Z` (planar face normal), `|Z` (planar face normal / line edge parallel), `#Z` (perpendicular), `%CIRCLE %PLANE ...`. Words: `top bottom left right front back` = `>Z <Z <X >X <Y >Y`.
  - Keywords: `type=`, `created_by=` (a bare part name or a string), `radius=`, `min_radius/max_radius`, `min_length/max_length` (edges), `min_area/max_area` (faces), `min_x .. max_z` (centre position).
- **Language**: `faces(part, ...)`, `edges(part, ...)` (plural, ≥ 1 match) and `face(...)`, `edge(...)` (exactly 1 match); method form `part.edges(...)`. Selections are values; `Model::selections` exposes named ones. Needs string literals (`"..."`, `'...'`) in lexer, EBNF and GBNF.
- **Errors**: empty selection lists the count after each filter and the tags/types present; singular selector with ≠ 1 match lists the matches (type, centre, radius) and suggests a filter.

Rejected:
- Index-based or geometry-only naming: breaks when an earlier dimension changes (the point of the task).
- Tags kept in Rust and matched by geometry after each op: fragile on splits/merges; OCCT history is exact.
- Bare-word selectors `faces(top)`: collide with variable names; strings are unambiguous and match CadQuery.
- Full CadQuery selector grammar (`and/or/not`, `>Z[1]`): later, if the benchmark shows the need.

Edge cases: through-hole with coplanar caps (coincident faces), blind hole (bottom disk normal +Z), seam edges count (cylinder hole = 2 circles + 1 seam line), tag survives move/rotate after a boolean, ties in `>Z` (box top has 4 edges), `+Z` on edges (error: faces only), unknown tag (error lists tags).

## Result
- Kernel: `Kernel::tagged`, `faces`, `edges` (`SubShape`: kind, tags, centre, area/length, radius, normal, line direction, axis, bbox). Tags live in the C++ `Shape` and follow OCCT history through booleans (after `SimplifyResult`) and transforms; edges also inherit the tags of their faces.
- `cad-core::select`: CadQuery-style strings (`>Z <Z +Z -Z |Z #Z %TYPE`, words top/bottom/left/right/front/back), keywords `type`, `created_by`, `radius`, `min/max_radius`, `min/max_length` (edges), `min/max_area` (faces), `min/max_x|y|z`. Filters AND-combine; extremes run last.
- Language: string literals; `faces/edges` (≥ 1 match), `face/edge` (exactly 1); primitives tagged with their statement name; `Model::selections`. EBNF, GBNF, `grammar/examples/selectors.cad` updated.
- Stability: `edges(created_by=bore)` = 2 circles + 1 seam for bore radius 1.5, 3, 5, after a later move; also for flush and overshooting cutters.
- Checks: 25 (23 in the test commit + 2 review checks, all seen red), provenance analytic.
- Known limits: no `or`/`not`/index (`>Z[1]`) selectors; selections are not yet consumed by any feature (fillet/chamfer in T006); tags only via primitives (a statement with no primitive adds no tag).
