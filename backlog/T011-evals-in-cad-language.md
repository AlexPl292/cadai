---
id: T011
title: Golden eval parts as .cad files
status: ready
priority: 5
depends: [T005]
---

## Goal
The eval parts exercise the language, not the Rust API. Split from T005 (too big for one iteration).

## Acceptance criteria
- The 3 eval parts from T004 move from `model.rs` to `model.cad` and still pass with the same `expected.json`.
- The eval runner evaluates every `evals/parts/<name>/model.cad` with `cad-lang`; no Rust registry of models.
- A `.cad` file with a language error makes that part fail with the error line/col in the report, not a panic.
- The harness checks and `evals/README.md` describe the new layout.

## Research

## Result
