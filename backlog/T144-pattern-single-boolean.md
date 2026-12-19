---
id: T144
title: One boolean for a whole pattern
status: ready
priority: 4
depends: []
---

## Goal
Patterns of many holes are slow when each copy is a separate boolean (build123d #509, #1030:
builder mode thousands of times slower; `docs/research-complaints.md`, opportunity 9). cadai's
patterns (T056) should cut or fuse all copies in one multi-tool boolean.

## Acceptance criteria
- Pattern cuts/fuses use one `BRepAlgoAPI` call with all tools (or a measured better split).
- Checks: a plate with a 20×20 hole grid (400 holes): volume from the formula, and wall time
  under a limit written in the test (measure today's time first, set the limit ≥ 5× faster or
  explain in Research why not). Existing pattern checks stay green.

## Research
(empty)

## Result
(empty)
