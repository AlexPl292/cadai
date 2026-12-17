---
id: T007
title: Semantic, stable selectors (topological naming)
status: ready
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

## Result
