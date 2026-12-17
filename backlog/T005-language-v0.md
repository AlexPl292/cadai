---
id: T005
title: Model language v0 - design and parser
status: ready
priority: 5
depends: [T003]
---

## Goal
A text format for a part's step-by-step feature history that LLMs write correctly on the first try.

## Acceptance criteria
- Design note in Research: compare at least Sculta-Pipe, a build123d-like Python subset, and an OpenSCAD-like syntax. Criteria: closeness to LLM training data, token count for 3 sample parts, error-recovery quality. Write the decision and the sample parts in all candidates.
- Grammar file (`grammar/`) and parser in `cad-lang`.
- Evaluator for T003 ops; named parts; numeric variables and expressions.
- Errors carry line/col and a hint; tests cover: unknown op, wrong arg count, typo with a suggestion, invalid geometry.
- The 3 eval parts from T004 move to `.cad` files and still pass.

## Research

## Result
