---
id: T009
title: LLM benchmark - the product metric
status: ready
priority: 9
depends: [T008, T025]
---

## Goal
Measure how well agents build parts with cadai. This becomes the main signal for what to work on next.

## Acceptance criteria
- `bench/tasks/`: ≥ 15 part prompts (text + dimensions) of rising difficulty, each with an oracle reference part. Keep the existing `speaker-wall-mount` task (format in `bench/README.md`) as the hardest one.
- Runner: a headless agent (`claude -p` with the cadai MCP) solves each task; score = valid solid + metrics within tolerance (volume, bbox, face-type counts) + turns + tokens.
- Results stored in `bench/results/<date>.json`; a summary line goes to the journal.
- Same tasks with build123d as baseline condition, for comparison.
- The Plan phase of `next-task` uses failing benchmark cases as the top source of new tasks.

## Research

## Result
