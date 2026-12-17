---
id: T022
title: A cut that splits the part into separate solids gives a clear error
status: done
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
- Chosen: check in the language layer, as T021: after every cut compare solid counts; an
  error if the result has more solids than the part (the first operand). One helper,
  `check_not_split`, called by `-`, `difference`, `cut_some` (pocket, groove, hole), `shell`
  and `&`/`intersection`. `&` is not in the criteria, but it splits a part the same way and
  costs one call; leaving it would keep the gap the goal wants closed.
- Rejected: `solids > 1` alone (same result today, but wrong for a multi-solid operand);
  kernel-level check (no statement name).
- Hole: the error is reported at its point (T019 convention), via `cut_some`.
- Shell: probes show OCCT `MakeThickSolid` fails ("did not finish") instead of returning
  separate walls (box with 4 side faces open; cylinder with its side open). So no red check
  exists for shell; its check is a guard of the current error, and the rule is still applied
  to the shell result.
- Edge cases: a cutter that leaves the part touching itself only along an edge gives 2 solids
  in OCCT → error, consistent with T021.

## Result
- Built: `not_split` in `cad-lang`: `-`, `difference` (+ aliases), `&`, `intersection`
  (+ aliases), `pocket`, `groove`, `hole` and `shell` reject a result with more solids than
  the part; message names the operation, the statement and the solid count; hint per
  operation. Rule in `grammar/cad.ebnf`.
- Checks: 9 in `crates/cad-lang/tests/split.rs` (7 red first; 2 guards: one-solid cut, shell).
- Gate green, evals 12/12 unchanged.
- Known limits: shell has no red check — OCCT fails before it could split, so the rule there
  is defensive. The first operand is "the part"; a multi-solid first operand is compared by
  count only.
