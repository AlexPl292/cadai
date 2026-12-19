---
id: T135
title: Fewer turns - self-check in the language and drawing-ready observation
status: ready
priority: 2
depends: [T130]
---

## Goal
An agent with build123d must write extra code to measure its part (volume, mass, bbox) and
compare it with the drawing. cadai can save these turns: every eval result already has a
compact observation, and the language can state expectations. Make an agent need fewer
tool calls from first model to verified part (see `docs/vision.md`, "Competitive advantage").

## Acceptance criteria
- `expect(...)` in the language: e.g. `expect(result, volume=..., mass=..., bbox=..., tol=...)`
  and simple dimension checks (distance between two selected features). A failed expectation
  is a non-fatal report line with the measured value and the difference, at the line/col of the
  `expect`; the model still evaluates.
- `material(result, density=7.85, unit="g/cm3")` or a `density=` option: the observation
  then shows mass in g. Common materials by name (steel, aluminium 6061, ABS, PLA) with
  densities from a cited table.
- The default observation of `cad run` / MCP eval holds: validity, solids, volume, mass (when a
  density is set), bbox size, and the expect results, within ~100 tokens (budget check).
- Skills (short form, T131 budget) tell the agent to write expectations from the drawing first.
- Checks: language tests for expect pass/fail/positions, mass from density (analytic),
  observation budget test.

## Research
(empty)

## Result
(empty)
