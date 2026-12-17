---
id: T015
title: Machine-check the GBNF grammar
status: ready
priority: 11
depends: [T005]
---

## Goal
`grammar/cad.gbnf` is meant for constrained decoding, but no check runs it. A drift between GBNF and parser would make constrained decoding reject valid programs or allow invalid ones.

## Acceptance criteria
- A check loads `grammar/cad.gbnf` with a real GBNF engine (e.g. llama.cpp grammar parser via a pinned Python package, run like the oracle with `uv`) and accepts every `grammar/examples/*.cad`.
- The same check rejects a set of invalid programs that the parser also rejects (missing `=`, unclosed `(`, stray `@`).
- Documented how to run it; if it needs `uv`, it runs next to the oracle self-test, not in the gate.

## Research

## Result
