---
id: T109
title: A missing comma on one line before a one-item list names the comma
status: done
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
- Chosen: an index `[` touches its value (no space or tab before it), in and out of
  brackets. `v [i]` is a parse error at that `[`, with the hint "add a `,` before it if it
  starts a new list item; to index, remove the space". The line GBNF already has no
  whitespace before `index`; the bracket GBNF changes `ws index` → `index`, so both agree.
- The lexer records for each token whether whitespace precedes it; the parser reads that
  flag in the postfix loop. The T108 new-line error stays first (more specific).
- Rejected: only inside brackets (top-level `v [i]` then differs from the GBNF line rule);
  checking the item type at evaluation (the wrong value is already a number).
- No eval model, example or skill text uses a space before an index (grep).

## Result
- Built: lexer returns a per-token "whitespace before" flag; the parser postfix loop
  rejects an index `[` after a space (in and out of brackets) with a hint naming the
  missing `,` and `v[i]`. GBNF bracket rule `ws index` → `index`; EBNF note.
- Checks d970da3: 3 tests in `crates/cad-lang/tests/spaced_index.rs`, 1 GBNF pytest.
  The two error checks and the GBNF check were red first; the valid-forms check passes
  by design (regression guard).
- Review: no findings. Gate green, 25/25 evals; GBNF pytest 23/23.
- Known limit: none found.
