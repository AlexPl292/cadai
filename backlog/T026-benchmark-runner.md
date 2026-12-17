---
id: T026
title: Run and score the LLM benchmark
status: ready
priority: 9
depends: [T009]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Run each prompt in a fresh headless agent (claude -p with cadai MCP or Codex equivalent) and repeat with build123d as baseline. Hide references and eval solutions.
- Record valid solid, volume and bbox within tolerance, exact face-type counts, turns and tokens. Use T012 criteria for the mount.
- Store results in bench/results/<date>.json and summarize them in the journal.
- Verify Plan prioritizes failing benchmark cases.

## Research

## Result
