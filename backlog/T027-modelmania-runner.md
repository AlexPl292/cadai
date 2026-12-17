---
id: T027
title: ModelMania benchmark runner - the north-star metric
status: ready
priority: 9
depends: [T008, T013, T025, T014]
---

## Goal
Measure how many ModelMania years a fresh agent solves with cadai, and turn every failure into work.

## Acceptance criteria
- Runner: for each complete year, a fresh headless agent session (`AGENT=claude|codex`) gets only `task.md`, the drawing files, and the cadai docs/MCP. It builds Phase 1, reports mass, then applies Phase 2 by editing the model and reports mass again.
- Score per phase: pass if mass is within 0.5% of the official answer (or the tolerance the official answer states), plus validity of the solid. Also record turns, tokens, wall time.
- Results in `bench/results/modelmania-<date>.json`; a summary line (`phase1 X/N, phase2 Y/N`) in the journal.
- Failure triage per year: cadai missing feature | cadai bug | agent misread the drawing | ambiguous drawing. Every cadai-side cause becomes a backlog task.
- The `next-task` Plan phase treats failing ModelMania years as the top source of new tasks.
- Baseline condition: the same runner with build123d instead of cadai, to compare.

## Research

## Result
