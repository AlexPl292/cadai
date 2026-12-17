---
id: T044
title: Run isolated paired benchmark sessions
status: ready
priority: 9
depends: [T041]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Run each T032 job in a fresh headless agent (claude -p with cadai MCP or Codex equivalent) and repeat each prompt with build123d as baseline. Hide references and eval solutions.
- Use T038 for single solids. Record turns and tokens and use T012 criteria for the mount.
- Use T041 to store results in bench/results/<date>.json and summarize them in the journal.
- Verify Plan prioritizes failing benchmark cases.

## Research

## Result
