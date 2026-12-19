---
id: T130
title: Advantage report - paired cadai vs build123d metrics per task
status: ready
priority: 1
depends: []
---

## Goal
The owner's top priority: cadai must beat build123d for agents (see `docs/vision.md`,
"Competitive advantage"). Today no report shows the difference. Every published bench run
(`bench/results/<stamp>.json`, `modelmania-<stamp>.json`) has per-row tokens, turns and wall
time, but nothing compares them per task across runs.

## Acceptance criteria
- A host command (e.g. `cargo run -p cad-evals --bin advantage -- bench/results`) reads all
  published result files and writes `bench/results/advantage.md` and `advantage.json`:
  - per task/year-phase and in total: success rate, input tokens, output tokens, turns, wall
    time for each backend, and the cadai/build123d ratio;
  - only pairs where both backends ran in the same run are compared;
  - official and community ModelMania tiers counted apart.
- `scripts/bench.sh` regenerates the report after each run (still commits only `bench/results/`).
- `next-task` Plan step reads `advantage.md` first and prefers tasks for the worst ratios.
- Checks: fixture result files with known numbers → exact report values; a run with a missing
  backend is skipped; empty dir gives a clear message.
- No live agent session in the iteration (rule 9): fixtures only.

## Research
(empty)

## Result
(empty)
