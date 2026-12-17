---
id: T022
title: A cut that splits the part into separate solids gives a clear error
status: ready
priority: 8
depends: [T021]
---

## Goal
`box(30, 10, 10) - box(10, 10, 10).move(10, 0, 0)` returns 2 solids without a word. An agent
then reads one volume for two pieces. T021 made union-like operations keep one connected
solid; its rule compares against the operands, so a part that a cut already split passes
later unions too (T021 review). Close the gap at the source.

## Acceptance criteria
- `-` / `difference`, `pocket`, `groove`, `hole` and `shell` give a clear error naming the
  statement when the result has more solids than the part, with a hint (cut depth/position).
- Rule written in `grammar/cad.ebnf` next to the T021 rule.
- Checks for each operation; a cut that leaves one solid still passes; no change in the
  existing eval parts.

## Research

## Result
