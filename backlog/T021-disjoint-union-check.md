---
id: T021
title: Disjoint union and pad give a clear error or a documented multi-solid result
status: done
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
- Chosen: check in the language layer (`fuse_connected` in `eval.rs`): fuse, then compare
  solid counts; an error if the result has more solids than either operand. The language layer
  knows the statement name and the operation, so the message and hint can be specific.
- Choice for `union`/`+`: error, not a multi-solid result. One part = one connected solid; a
  disjoint union is almost always a placement mistake, and no observation exists yet (T008)
  that could report a solid count.
- Rejected: `solids > 1` (breaks pads on a part that a cut already split); kernel-level check
  (no statement name for the message); check at the statement end (order-independent, but a
  later operation would act on a hidden multi-solid value).
- Edge cases: operands touching only along an edge or at a point fuse into 2 solids (OCCT does
  not merge non-manifold contact) → error; face contact → one solid. Order matters:
  `a + b + bridge` fails if `a` and `b` are disjoint; the hint says to add in a touching order.

## Result
- Built: `union`/`fuse`/`add`/`join`, `+`, `pad` (+ aliases), `revolution` (+ alias) reject a
  result with more solids than either operand; message names the operation, the statement and
  the solid count; hint per operation. Rule in `grammar/cad.ebnf`.
- Checks: 8 in `crates/cad-lang/tests/disjoint.rs` (7 red first; 1 false-positive guard).
- Gate green, evals 12/12 unchanged.
- Known limits: a part split by a cut (`-`, pocket, ...) is still accepted, and a later union
  that touches one piece passes → T022.
