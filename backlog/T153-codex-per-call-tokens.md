---
id: T153
title: Codex bench traces get per-call input tokens from the session rollout
status: done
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
- Data: 169 local `codex exec` rollouts (codex-cli 0.178.0, code mode), read for structure only.
  The rollout has no `item_started`, only `event_msg` `item_completed` with item types
  `CommandExecution`, `FileChange`, `CollabAgentToolCall` (and `McpToolCall`, `WebSearch` by the
  same naming), plus untraced `ImageView`, `SubAgentActivity`, `Reasoning`, messages.
  Exec stream ids (`item_N`) differ from rollout ids (`exec-<uuid>`): the join is by order.
- Order of one API call k in the file: its tool call items (`custom_tool_call`/`function_call`),
  the actions they run (`item_completed`), the tool outputs, then `token_count` k. Checked on all
  169 files: no `token_count` while a tool call has no output yet. So `token_count` k closes
  segment k, and an action in segment k is first seen by API call k+1: value = the next distinct
  `token_count` total after the one that closes its segment.
- A command that finishes after its call's output (unified exec, background process; 30 of 169
  files) completes in a later segment; the segment rule gives the first call after its
  completion, which is when its output can reach the model.
- One file repeats a `token_count` with an unchanged total (no new call, `token_usage_record`
  count shows it): a total equal to the previous one is skipped. `info: null` is skipped.
- Join order: exec calls in order of their `item.completed` (the trace lists them by first
  appearance; a long command can start before and complete after another). Only completed
  calls join. Count mismatch or a type mismatch at a position → no values, `error` names it.
- No `thread.started` (the plain fake agent stream) → no lookup, no error: the existing trace
  checks keep their meaning. Rollout lookup: walk `sessions/*/*/*/` for a name ending
  `-<thread>.jsonl` (the date dir is the local start date, so it is not derived).
- `CODEX_HOME` comes from bench_run's environment (the agent inherits it), default `$HOME/.codex`.
- Fake agent: `FAKE_AGENT_ROLLOUT=full|short|none` emits `thread.started` and writes a rollout
  (full: matches its two calls; short: one action missing; none: no file) under `CODEX_HOME`.
- Rejected: `token_usage_record` (has `response_id` and per-call usage, but is new in 0.178 and
  the task names `token_count`); matching by command text (the trace must not keep text, and
  file changes have none).

## Result
- `evals/src/trace.rs`: `codex_thread`, `find_rollout` (walks `sessions/*/*/*/`), `join_rollout`
  (segment rule above, completion-order join, count and per-position type checks; no change on
  error). Errors name the thread, never a host path.
- `bench_run` joins the rollout for every Codex session with a `thread.started`; a failure is the
  session's trace `error` (`rollout: ...`), the run continues. `Config::codex_home` from
  `CODEX_HOME`, default `$HOME/.codex`.
- Fake agent: `FAKE_AGENT_ROLLOUT=full|short|none`.
- Checks: `evals/tests/trace.rs` (+6: fixture `codex-rollout-t2.jsonl` paired with the code-mode
  exec fixture, lookup, mismatch, no later call, `item.updated` order), `bench_run.rs` (+2).
- Limits: the segment rule is verified on codex-cli 0.178.0 rollouts only; a paired live exec
  stream was not available (rule 9), so the completion-order match is checked by the count and
  type guards, not on live data. With both `HOME` and `CODEX_HOME` unset the lookup uses `.codex`
  relative to the cwd (gives a "no rollout" error).
