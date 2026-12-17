---
id: T053
title: GBNF accepts newlines inside ( ) and [ ]
status: done
priority: 11
depends: [T015]
---

## Goal
The cadai parser accepts a call or a list split over several lines (`result = box(10,\n  20, 30)` evaluates to volume 6000). `grammar/cad.gbnf` does not model newlines inside `( )` and `[ ]`, so llama.cpp's validator rejects such a program. Under constrained decoding a model then cannot write the multi-line calls that long `polygon([...])` and `hole(...)` lines need.

## Acceptance criteria
- A new example `grammar/examples/*.cad` has a call and a list that span several lines, with a comment on one of the inner lines if the parser accepts that. The gate test `grammar_examples_parse_and_evaluate` passes on it.
- `cd grammar/check && uv run pytest` passes: llama.cpp's validator accepts the new example and still rejects every `grammar/invalid/*.cad`.
- A new invalid program `grammar/invalid/newline_outside_brackets.cad` (a binary operator split by a newline outside brackets, e.g. `a = 1 +\n 2`, if the parser rejects it; check first) is rejected by both the parser and the GBNF.
- The header comment of `grammar/cad.gbnf` no longer says newlines inside brackets are not modeled.

## Research
- Lexer (`crates/cad-lang/src/lexer.rs`): with bracket depth > 0 it drops `\n`; comments are always skipped up to `\n`. So inside brackets newlines and comments are plain whitespace, also between operators (`(2 +\n 3)` parses).
- Parser checked first: `a = 1 +\n 2` → "line 2, col 8: expected a value, found end of line".
- Chosen: duplicate the expression rules for bracket context (`bexpr`, `bsum`, `bterm`, `bunary`, `bpostfix`, `bprimary`) with `bws ::= ([ \t\n] | comment "\n")*`. Calls, groups and lists always switch to bracket context.
- Rejected: one set of rules with `bws` everywhere (would accept newlines outside brackets); a depth counter (GBNF has none).
- Edge cases: blank and comment-only lines inside a list, trailing comma before a newline, leading-dot chain inside `( )`.

## Result
- `grammar/cad.gbnf` models newlines and comments inside `( )` and `[ ]`. Inside brackets a chain may break before `.`, and a space may precede `(`.
- New fixtures: `grammar/examples/multiline.cad` (V 2858.63 = 600·5 − π·9·5), `grammar/examples/method_chain.cad` (V 5965.66 = 6000 − 4·(4 − π)·10), `grammar/invalid/newline_outside_brackets.cad`.
- Checks: GBNF pytest 20/20, gate green, 12/12 evals.
- Known limits: outside brackets the GBNF still accepts only a subset of the parser (no space before `(` or `.`, no `\r`). The GBNF is a generation grammar; a subset is enough.
