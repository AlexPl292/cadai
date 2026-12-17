---
id: T021
title: Disjoint union and pad give a clear error or a documented multi-solid result
status: in-progress
priority: 8
depends: [T017]
---

## Goal
`plate.pad(circle(4, at=[100, 0], plane=XY.offset(8)), 3)` and `a + b` with non-touching
operands silently return 2 solids. An agent then reads one volume for what it thinks is one
part. Found in the T017 review.

## Acceptance criteria
- `pad` whose new material does not touch the part gives a clear error naming the statement
  and suggesting the profile position or plane. Same for `revolution` (T018), whose
  revolved material can also miss the part.
- `union` / `+` of disjoint shapes either gives an error or a result whose solid count the
  observation reports; the choice is written in `grammar/cad.ebnf`.
- Checks for both cases; no change in the existing eval parts.

## Research

## Result
