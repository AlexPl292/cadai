---
id: T109
title: A missing comma on one line before a one-item list names the comma
status: ready
priority: 7
depends: [T108]
---

## Goal
`pts = [[0, 0] [1], [5, 5]]` parses `[0, 0] [1]` as an index and gives the number 0. The
error comes later from the consumer (`polygon`: "must be a 2D point, got a number").
T108 covers the new-line form and a `,` inside the index; this same-line, one-number form
is left. `[3, 5][k]` (no space) is a valid index and must keep working.

Found by the T108 reviewer.

## Acceptance criteria
- `pts = [[0, 0] [1], [5, 5]]\nresult = polygon(pts).extrude(1)` gives an error whose
  hint names a missing `,` between list items (assert only that the defect is gone).
- `[3, 5][1]` and `pts[1][0]` keep working (T104 checks green).
- GBNF agrees with the parser on both forms.

## Research

## Result
