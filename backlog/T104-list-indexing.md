---
id: T104
title: Index a list or vector with v[i]
status: done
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
- Approach: new AST node `ExprKind::Index { recv, index }`, pos = the `[` of the index. The
  parser's `postfix` loop takes `.name(args)` and `[expr]` in any order, so `pts[2][1]`,
  `[1, 2, 3][1]`, `f(x)[0]` and `a.f()[0].g()` all parse. No existing valid program has a
  `[` right after a primary (it was a parse error), so list literals keep their meaning.
- Evaluation: a number vector gives a number; a list (`Value::List`) gives its item value.
  Negative index counts from the end (Python). The index must be a whole number (within
  1e-9, so computed indices like `n / 2` work); out of range names the length.
- Other values (shape, profile, selection, plane, ...) give an error with the type and what
  to use instead (shape: `.faces(...)`/`.edges(...)`; profile: keep the points in a list).
- GBNF: `postfix ::= primary ("." name call | index)*` with `index ::= "[" bws bexpr bws "]"`,
  same in the bracket rules. No whitespace before `[` in line mode, like `.` (GBNF is
  for constrained decoding; the parser accepts more).
- Rejected: indexing as a function `item(v, i)` (agents write Python; the dry run tried
  `pu[0]`); slices `v[1:]` (no need seen yet).
- Edge cases: `v[-3]` on 2 items is out of range; nested index error at the second `[`;
  a list item keeps its value type (a point stays a vector).

## Result
- Built: `ExprKind::Index` (pos = the `[`), parsed in the postfix loop with methods in any
  order; `index_value` in `eval.rs`. Vector → number, list → item; negative from the end;
  whole index within 1e-9. Errors: out of range (names the length; empty list hint),
  non-whole, non-number, and shape/profile/selection/other types with a way out.
- Grammar: EBNF postfix rule, GBNF `index` rule (line and bracket forms), example
  `grammar/examples/indexing.cad`; spec `Indexing:` line; modeling skill line.
- Checks: 15 tests in `crates/cad-lang/tests/indexing.rs`, 1 spec test, GBNF example.
- Known limit: a missing `,` between list items reads as an index → T108.
