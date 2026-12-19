---
id: T147
title: Bench rows count tool calls, so the turns metric compares recovery cost
status: ready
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
(empty)

## Result
(empty)
