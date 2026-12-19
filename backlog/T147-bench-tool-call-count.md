---
id: T147
title: Bench rows count tool calls, so the turns metric compares recovery cost
status: done
priority: 2
depends: []
---

## Goal
`docs/vision.md` ranks turns / tool calls / failed evals third among the advantage metrics.
Every published bench session has `turns: 1`: for Claude, `claude_usage` takes `num_turns` of
the final `result` event, which counts user turns of the one-shot `-p` session, not the agent's
tool calls. So the turns ratio in `bench/results/advantage.md` is always 1.00 and says nothing.

## Acceptance criteria
- Task rows and ModelMania reports publish `tool_calls`: the number of `tool_use` blocks in the
  assistant messages of a Claude stream-json session, and the number of command/tool items of
  a Codex `exec --json` session. Fixture event streams with known counts → exact values.
- The advantage report (`cad_evals::advantage`) compares `tool_calls` like the other cost
  metrics (null for older files without it).
- Verify on a recorded stream-json fixture that the `result` event usage is the session total,
  not the last turn (output tokens of ~300 per session look low); write the finding in Research
  and fix the sum if it is per turn.
- Fixtures only, no live session (rule 9).

## Research
- The published bench sessions are Codex, not Claude: `scripts/autopilot.sh` runs the bench
  with `BENCH_AGENT=codex`. `turns: 1` comes from `codex_usage`: one `exec` = one
  `turn.completed`. Claude's `num_turns` does count turns (recorded autopilot log iter37:
  `num_turns` 100 = 99 main-agent `tool_use` blocks + 1).
- Usage totals (recorded sessions, not committed: `.autopilot/logs/*.claude.log`,
  `~/.codex/sessions/.../rollout-*.jsonl`):
  - Claude `result.usage` is the session total of the main agent: iter37 input 142 / cache
    creation 141403 / cache read 7277892 = exact sums over the 70 main-agent messages (last
    message alone: 152130 cache read). Subagent messages (`parent_tool_use_id` set) are left
    out; `modelUsage` includes them. Same for iter35. No fix needed.
  - Codex `turn.completed.usage` is the turn total: bench row slot_plate cadai (2026-12-19-0342)
    input 92677 / output 393 = the rollout's final `total_token_usage` (last call alone: 20255 /
    44). So ~300 output tokens per session is real (short sessions, no reasoning tokens).
- Codex item types in the bench's Codex build (recorded autopilot log iter23): each model call
  is a `tool_call` item (`exec`, code mode); the `command_execution` / `file_change` items it
  runs are separate items. Upstream `exec --json` has no `tool_call` items: there
  `command_execution`, `file_change`, `mcp_tool_call`, `web_search` are the calls.
- Chosen counting:
  - Claude: `tool_use` blocks in assistant events of the main agent (`parent_tool_use_id`
    null), same scope as `result.usage`.
  - Codex: distinct item ids over `item.started`/`item.completed`. A session with `tool_call`
    items counts `tool_call` + `collab_tool_call` (+ `mcp_tool_call`, `web_search`); a session
    without counts `command_execution` + `file_change` + `mcp_tool_call` + `web_search` +
    `collab_tool_call`. A started item that never completes (killed command) still counts.
- Rejected: counting all action items in code mode (one `exec` call that runs `pwd` and views
  an image would count 2); counting Claude subagent calls (their tokens are not in the row).
- Advantage report: new cost metric `tool_calls` after `turns`; null when a side lacks it.
  `turns` stays (removing it changes published report shapes for no gain).

## Result
- `Usage::tool_calls` from `claude_usage` and `codex_usage`; task rows, the mount row and
  ModelMania reports publish `tool_calls` (null without usage). `advantage` has a `tool_calls`
  cost metric and a "tool calls" column after "turns".
- Usage finding: Claude `result.usage` and Codex `turn.completed.usage` are session totals; no
  sum fix (Research). Claude totals leave subagents out; the call count has the same scope.
- Checks: `tool_calls.rs` (3, fixtures in `evals/tests/fixtures/`), `bench_run.rs` (rows,
  timeout null), `advantage.rs` (sums, ratios, null for older rows, Markdown column).
- Known limits: Claude server-side tools (`server_tool_use`, e.g. web search) are not counted,
  Codex `web_search` is (a pair always uses one agent, so ratios stay fair). Codex items outside
  a turn would still count (not seen in recorded sessions). Committed `advantage.*` keeps the
  old format until the next bench run regenerates it.
