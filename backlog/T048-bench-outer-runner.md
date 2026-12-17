---
id: T048
title: Outer-loop live benchmark runner (scripts/bench.sh)
status: ready
priority: 1
depends: []
---

## Goal
No live benchmark has run yet. Iterations cannot launch agent CLIs (constitution rule 9), so the runner is a script that the outer loop (`scripts/autopilot.sh`) runs between iterations. This task builds that script and proves it with a fake agent. The first real run happens when autopilot calls it.

## Acceptance criteria
- `scripts/bench.sh [--suite tasks|modelmania|all] [--limit N]` runs every job in a fresh temporary directory outside the repo:
  - Tasks corpus: jobs from `benchmark_jobs` (`bench/tasks/order.txt`), both backends (cadai, build123d).
  - ModelMania: every year with `benchmark_ready` phases in `bench/modelmania/manifest.json`; Phase 1, then Phase 2 as an edit of the Phase 1 model in the same session.
- The agent gets only the prompt (and the drawing files for ModelMania) plus the backend's docs/tools: for cadai the `cad` CLI/MCP, for build123d the oracle environment. References, `expected.json`, eval parts and answers are not reachable from the job directory.
- Agent command is configurable: `BENCH_AGENT=claude|codex|fake`. `fake` runs a script from `scripts/bench-fake-agent.sh` that writes a fixed result; tests use only `fake`.
- Each job has a timeout (`BENCH_TIMEOUT`, default 900 s) and records: pass/fail per scored metric, turns, tokens, wall time, final model source, error text.
- Results go to `bench/results/<date>-<suite>.json` through the existing report code (`publish_reports`, `session_report`, scoring in `cad-evals`); a summary line is printed (`tasks cadai X/N, build123d Y/N; modelmania phase1 A/B, phase2 C/D`).
- The script commits its own results: `chore(bench): <suite> results <date>`, only files under `bench/results/`.
- Tests (with `fake`): job isolation (no reference file under the job dir), timeout handling, result file shape, commit contains only `bench/results/`.
- After this task: set T012, T014 and the old runner tasks (T044, T045, T047) consistent with it; the Plan phase reads the newest `bench/results/*.json`.

## Research

## Result
