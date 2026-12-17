---
id: T053
title: GBNF accepts newlines inside ( ) and [ ]
status: in-progress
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

## Result
