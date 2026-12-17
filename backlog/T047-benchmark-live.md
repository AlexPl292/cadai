---
id: T047
title: Run isolated paired benchmark sessions
status: blocked
priority: 9
depends: [T044]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Run each T032 job in a fresh headless agent (claude -p with cadai MCP or Codex equivalent) and repeat each prompt with build123d as baseline. Hide references and eval solutions.
- Use T038 for single solids. Record turns and tokens and use T012 criteria for the mount.
- Use T041 to store results in bench/results/<date>.json and summarize them in the journal.

## Research

## Result

## Superseded
Blocked 2026-12-17 by the owner session: goal split repeatedly without a live run (split treadmill). Replaced by T048 (outer-loop runner, constitution rule 9). The T044 Plan change already committed stays.
