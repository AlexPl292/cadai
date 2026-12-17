---
id: T011
title: Golden eval parts as .cad files
status: done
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
- Approach: `run_suite(root)` takes only the parts root. Each directory needs `model.cad`, `oracle.py`, `expected.json`. The runner evaluates `model.cad` with `cad_lang::eval(&OcctKernel, src)` and compares `metrics(model.result())`. `cad-lang` becomes a normal dependency of `cad-evals`. `src/parts.rs`, `models()`, `ModelFn` and every `model.rs` go away.
- Error format: a `LangError` becomes one problem line `model.cad:LINE:COL: <message> Hint: <hint>` (compiler style, so an agent can jump to the position). Kernel errors inside the language already arrive as `LangError` with the statement position.
- Rejected: keep `model.rs` as a fallback (two sources of truth; the criterion forbids a Rust registry); `catch_unwind` around eval (cad-lang returns `Result` for every user error; OCCT signals are T010).
- Check changes: the T004 harness checks used the registry (`models()`, `ModelFn`). They are rewritten for the new API with the same intent: dir without model → dir without `model.cad`; failing Rust model → failing `.cad` model. "Model without dir" has no meaning without a registry and is dropped. `tests/cad_models.rs` (T005) is covered by `suite_passes` and is removed.
- Edge cases: syntax error, unknown name, kernel error inside the language (disjoint intersection), one bad part must not stop the others, leftover `model.rs` in the repo.

## Result
- Built: `cad_evals::run_suite(root)` evaluates every `evals/parts/<name>/model.cad` with `cad-lang`; no registry. `model.rs` files and `src/parts.rs` removed. Language errors fail only that part, as `model.cad:LINE:COL: <message> Hint: <hint>`. README describes the layout.
- Numbers: 3/3 parts pass with unchanged `expected.json`; 29 harness checks (14 new or rewritten, all red on the stub); gate ~1.6 s warm.
- Known limits: no `catch_unwind` around eval (OCCT signals stay T010).
