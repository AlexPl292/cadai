---
id: T009
title: LLM benchmark - the product metric
status: in-progress
priority: 9
depends: [T008, T025]
---

## Goal
Measure how well agents build parts with cadai. This becomes the main signal for what to work on next.

## Acceptance criteria
- `bench/tasks/`: ≥ 15 part prompts (text + dimensions) of rising difficulty, each with an oracle reference part. Keep the existing `speaker-wall-mount` task (format in `bench/README.md`) as the hardest one.

## Research
Split agent execution into T026 because the corpus can be checked independently of CLI sessions and token accounting. Reuse T004's twelve build123d parts via relative references to avoid stale copies. Add two analytic primitives. Keep T012's multi-output reference separate and last. Difficulty follows feature complexity.

## Result
