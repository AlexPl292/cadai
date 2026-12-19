---
id: T132
title: Language density - fewer tokens per part than build123d, familiar vocabulary
status: in-progress
priority: 2
depends: [T131]
---

## Goal
The owner asks: make the cadai language denser (fewer tokens per part), or reuse an existing
typed language the model already knows, so the model does not have to learn cadai.
cadai is already a Python-expression subset; the unknown part for a model is mostly the
vocabulary (function names, argument names, selectors). Decide with numbers.

## Acceptance criteria
- Corpus: every golden part in `evals/parts/*` has `model.cad` (cadai) and `oracle.py`
  (build123d). Count tokens of both with the T131 tokenizer proxy; write a table per part and
  totals in Research.
- Compare at least these options on the same corpus (hand-write a few parts in each, or
  estimate from the grammar): (a) cadai today; (b) cadai with build123d/CadQuery names where
  cadai differs (aliases already exist — measure the main names); (c) a denser cadai (short
  positional forms, method chains, defaults); (d) reuse of an existing language as-is (a
  build123d Python subset run in a sandbox, OpenSCAD, CadQuery). For (d), weigh: model prior
  knowledge, sandboxing (no arbitrary Python), GBNF / constrained decoding, error positions.
- Decision in Research with the numbers. Then implement the chosen changes that are small
  (aliases, defaults, shorter forms) with checks; split big ones into new tasks (rule 8).
- Target, checked in the gate: total tokens of the corpus in cadai ≤ 0.8 × build123d.
- No change may break existing `.cad` files without a migration of all golden parts.

## Research
(empty)

## Result
(empty)
