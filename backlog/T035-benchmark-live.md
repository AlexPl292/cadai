---
id: T035
title: Account for Codex benchmark usage
status: done
priority: 9
depends: [T032]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Count completed turns and sum input and output tokens from Codex exec --json events. Ignore unrelated events and avoid double counting cached inputs.
- Reject malformed events, missing or invalid usage, overflow, failed turns and empty or unfinished sessions with line or EOF context.

## Research
Codex exec --json emits JSONL. Use turn.started/completed boundaries and integer usage fields instead of estimating from text. Count CLI turns separately from tool calls. Test synthetic streams before T038 integrates isolated execution, scoring and reporting for 30 sessions.

## Result
codex_usage counts completed CLI turns and input/output tokens with line and EOF diagnostics. Two synthetic tests passed. Live validation remains in T038.
