---
id: T138
title: Deadline on every kernel operation
status: ready
priority: 2
depends: []
---

## Goal
OCCT hangs are reported in every related repo, many still open (`docs/research-complaints.md`,
opportunity 1: CadQuery #1927, build123d #980 and #1354, FreeCAD #31457). cadai has a watchdog
(`with_deadline`) only for `draft` (T110). An eval must always return: extend the deadline to
every long-running kernel call (booleans, fillet, chamfer, shell, offset, sweep, loft, draft,
STEP/STL I/O, meshing).

## Acceptance criteria
- One deadline mechanism used by all these shim calls; a default per eval and an option to set
  it (CLI flag / MCP argument / language `timeout=` if natural). Decide in Research.
- A hit deadline is an `Err` naming the operation, its line/col, the elapsed time and a way out
  (simplify the input, change the parameter that matters for that op).
- Checks: rebuild at least two known hang cases from the cited issues (confirm each hangs in the
  build123d oracle with a 30 s timeout) → cadai returns an error within the deadline; the T110
  checks stay green; no measurable slowdown of the golden evals (time them before/after).

## Research
(empty)

## Result
(empty)
