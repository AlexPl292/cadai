---
id: T108
title: A missing comma between list items names the comma, not the index
status: done
priority: 6
depends: [T104]
---

## Goal
Since T104, `[a, b]` followed by `[c, d]` (missing `,` between list items, often on two
lines) parses as an index (Python rule). The error then says "expected `]` to close the
index `[`, found `,`. Hint: Add the missing `]`." and sends the agent the wrong way. A
two-item index like `[0, 0]\n  [1],` silently gives a number, and the error comes later
from the consumer (e.g. `polygon`: "must be a 2D point, got a number").

Found by the T104 reviewer. The review check was not added in T104: auto mode blocked the
change to `crates/cad-lang/tests/indexing.rs` after the test commit.

## Acceptance criteria
- `p = polyline([\n  [0, 0]\n  [10, 0],\n  [0, 5],\n])` gives a parse error whose hint
  says to add a `,` before the `[` if it starts a new list item.
- An index whose value is a list literal item that is itself a list literal (`[0, 0]\n  [1]`
  inside a list) gives an error or a hint naming the possible missing `,` (decide in
  Research; assert only that the defect is gone).
- Existing T104 checks stay green.

## Research
- Chosen: inside brackets, an index `[` must be on the same line as the token before it.
  A `[` at the start of a line after a value is a parse error at that `[`, with the hint
  "add a `,` after the item before it". No valid program needs an index on a new line.
- A `,` inside an index (`[[0, 0] [10, 0]]`) gets its own error: an index takes one
  number; hint: add a `,` before that `[`, or `p[1][0]` to index twice.
- GBNF: bracket form `bws index` → `ws index` (spaces and tabs only), so both sides agree.
- Rejected: forbid indexing a list literal (`[3, 5][k]` is valid and useful); a hint only
  at the consumer (`polygon`) error (the wrong value travels far before it).
- Edge case not covered: a one-number index on the same line (`[[0, 0] [1], ...]`) → T109.

## Result
- Built: two parse errors in `parser.rs` postfix loop (new-line index; `,` in an index).
  GBNF bracket form needs `ws` before an index; EBNF spec line.
- Checks: 4 tests in `crates/cad-lang/tests/missing_comma.rs`, 1 GBNF pytest (one-item
  case; the two-item case was already rejected by the GBNF, so it tested nothing).
- Review: no major; 1 minor (same-line one-number index) → T109.
- Known limit: T109.
