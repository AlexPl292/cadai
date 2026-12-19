---
id: T139
title: Boolean retry ladder - fuzzy value, glue, seam rotation
status: ready
priority: 2
depends: [T137]
---

## Goal
Booleans fail or give bad results on near-coincident faces and tangent contacts; users fix it
by hand with a fuzzy value or glue mode (`docs/research-complaints.md`, opportunity 3:
CadQuery #1183, #949, #2020; build123d #1390; OCCT forum threads on fuzzy/glue). cadai can do
this automatically: when a boolean fails or fails the T137 invariants, retry with a ladder.

## Acceptance criteria
- Ladder: plain → fuzzy 1e-7 … 1e-4 (relative to the model size) → glue mode when faces
  coincide → seam rotation of closed faces (T072 has one case). Stop at the first result that is
  valid and passes the T137 invariants. The observation says which step was used.
- Checks: reproducers from the cited issues rebuilt in cadai, expected volumes from formulas;
  each fails (or is wrong) without the ladder and passes with it. Existing boolean checks stay
  green; time of the golden evals does not grow measurably (the ladder runs only on failure).

## Research
(empty)

## Result
(empty)
