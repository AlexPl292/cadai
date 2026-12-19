---
id: T153
title: Codex bench traces get per-call input tokens from the session rollout
status: ready
priority: 3
depends: [T148]
---

## Goal
The bench runs Codex, and Codex `exec --json` has usage only per turn (one turn = the whole
session). So `bench/results/trace-<date>.json` has `input_tokens: null` for every Codex call, and
a plan cannot see which call made the context grow. The Codex rollout file
(`$CODEX_HOME/sessions/YYYY/MM/DD/rollout-*-<thread_id>.jsonl`, default `~/.codex`) has an
`event_msg` `token_count` event after each API call with the cumulative
`info.total_token_usage.input_tokens`. Join it into the trace.

## Acceptance criteria
- `bench_run` finds the rollout of a Codex session by the `thread_id` of the `thread.started`
  event (under `CODEX_HOME`, default `~/.codex`) and fills `input_tokens` of each traced call
  with the cumulative input of the first API call after it. Tested on a fixture rollout and
  exec stream in a temp `CODEX_HOME`, values counted by hand from the fixture.
- No rollout, or a rollout whose call count does not match the exec stream: `input_tokens`
  stays null and the session's trace `error` says why; the run does not fail.
- The last filled value equals the row's `input_tokens` when the rollout is complete (fixture).
- Tested with the fake agent (rule 9: no live session in the iteration).

## Research
(empty)

## Result
(empty)
