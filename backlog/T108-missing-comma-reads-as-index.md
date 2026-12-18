---
id: T108
title: A missing comma between list items names the comma, not the index
status: in-progress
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

## Result
