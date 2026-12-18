---
id: T104
title: Index a list or vector with v[i]
status: ready
priority: 5
depends: []
---

## Goal
Agents write Python-like code. In a dry run of ModelMania 2020 Phase 1 the first try at the
plan geometry used `pu[0]` and `pu[1]` on a computed point (`pu = [-a, 0] + d * s`); cadai
gave a parse error ("expected `]` to close the vector `[`, found `[`") with no hint that
indexing does not exist. The workaround (one scalar per coordinate) doubled the lines and
made the rotation formulas long. Indexing a list value is a small grammar step with a clear
need.

## Acceptance criteria
- Grammar: postfix `[ expr ]` after a primary or a postfix call: `v[0]`, `pts[2][1]`,
  `[1, 2, 3][1]`, `f(x)[0]`. EBNF (`grammar/cad.ebnf`, the spec comment) and GBNF
  (`grammar/cad.gbnf`) updated; `cd grammar/check && uv run pytest` green.
- Value: `v = [3, 4]` then `x = v[0] * 2` evaluates to 6 (analytic); `p = [[0, 0], [10, 0], [0, 5]]`
  then `polygon(p)` area unchanged and `p[1][0]` = 10; negative index `v[-1]` = last item
  (Python rule).
- Errors (LLM-readable, line/col at the `[` of the index): index out of range names the
  length (`v[2]` on a 2-item list: "index 2 out of range for a list of 2 items"); a
  non-whole or non-number index; indexing a shape or a profile names the type and says what
  to use instead.
- The spec text (`cad spec`) lists indexing with one example.
- `[a, b]` as a list literal still parses everywhere it did (existing parser tests green).

## Research

## Result
