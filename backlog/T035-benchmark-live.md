---
id: T035
title: Run and report paired benchmark sessions
status: ready
priority: 9
depends: [T032]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Run each T032 job in a fresh headless agent (claude -p with cadai MCP or Codex equivalent) and repeat each prompt with build123d as baseline. Hide references and eval solutions.
- Use T029 references. Record T026 verdicts, turns and tokens. Use T012 criteria for the mount.
- Store results in bench/results/<date>.json and summarize them in the journal.
- Verify Plan prioritizes failing benchmark cases.

## Research

## Result
