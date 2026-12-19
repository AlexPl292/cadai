---
id: T131
title: Token budget - cadai sessions cost no more than build123d
status: done
priority: 1
depends: []
---

## Goal
cadai bench sessions use 7–28 % more input tokens than build123d sessions (2026-12-18/19 runs;
ModelMania 2.80 M vs 2.19 M). The model knows Python/build123d from training; for cadai it reads
skills (~18 KB) and the spec, and tool outputs may be verbose. Find where the tokens go and cut
them. Target: cadai input tokens per solved task ≤ build123d (measured by the next live runs).

## Acceptance criteria
- Measurement (offline, no live session — rule 9): a script/test reports the token size of
  everything a cadai session reads: `cad skills show` outputs, `cad spec` / MCP `spec`, the
  bench session prompt, and typical `cad run` outputs (success, error) for the eval parts.
  Token count by a fixed tokenizer proxy (e.g. `tiktoken` cl100k in `oracle/` env, or chars/4),
  written down in Research with the numbers per item.
- From the logs of the published live sessions (`bench/results/*`, session sources and the
  `.autopilot/logs/*-bench.log` transcripts if present), list where cadai sessions spent tokens
  that build123d sessions did not (reading docs, retries, large outputs).
- Cut: a short default skill (core workflow + language card), the rest on demand by topic;
  terse tool outputs by default (detail on request). Budget checks in the gate: the default
  skill + session prompt stay under a fixed token budget written in the test (set it ≥ 40 %
  below today's size).
- The skill integrity check (no benchmark answers in skills) stays green.

## Research
Token proxy: chars / 4. The bench counts input tokens per API call (`input + cache_creation +
cache_read`, `evals/src/bench.rs`), so text read at the start is paid again on every later turn.

Sizes on the base 5794391 (chars → tokens):
| item | chars | tokens |
|---|---|---|
| session prompt, tasks / modelmania (cadai) | 510 / 689 | 128 / 173 |
| session prompt, tasks / modelmania (build123d) | 345 / 463 | 87 / 116 |
| `cad skills show cadai-modeling` | 11050 | 2763 |
| `cad skills show cadai-from-drawing` | 3750 | 938 |
| `cad spec` / MCP `spec` | 23809 | 5953 |
| `cad help` | 766 | 192 |
| `cad eval` success, 25 eval parts | 141–189 | 35–47 |
| `cad eval` errors (unknown fn, bad selector, failed fillet) | 298–688 | 75–172 |
| `cad inspect`, 25 eval parts (on request) | 654–7812 | 164–1953 |

- The cadai prompt sends the agent to the skill, `cad spec` and `cad help`: 9034 tokens
  (tasks) and 10016 (modelmania) before the first line of model. build123d sessions read
  nothing. Over 40 API calls that is ~360k input tokens, the order of the gap in the bench
  (2003 P1: build123d 413k, cadai ×2.72).
- Tool outputs are already terse (eval ≤ 50 tokens; errors ≤ 200). `inspect` is the detail on
  request. No output change.
- Session logs: bench sessions are not persisted (no `cadai-job-*` transcripts under any
  Claude projects dir; `bench/results` holds only totals; `.autopilot/logs/*-bench.log` holds
  only progress lines like `bench: modelmania 2003 (cadai)`, no turns). So the "where did cadai spend"
  list is the measurement above, not a per-turn trace. Follow-up: keep the stream-json of
  each session in the job result (T148).

Approach:
- `cadai-modeling/SKILL.md` becomes a dense card (loop, language card, selectors); pitfalls of
  fillets and advanced features move to `references/*.md`, loaded on demand. Existing checks
  pin ~25 keywords in SKILL.md (`hull(`, `loft_add(`, "tangent junction", "sliver", a
  `- Draft:` line with `type="cylinder"` ...); the card keeps them all, so no check changes.
- `cadai-from-drawing` keeps only what the model does not know (axes mapping, units variable,
  history edit rules).
- `cad spec <topic>` (MCP `spec` `topic`): one section of the reference, by section name
  (`selectors`, `edge-features`) or by function name (`fillet` → its section). Bare `cad spec`
  stays the full reference (existing checks).
- Prompt: read the skill; `cad spec <topic>` on demand; no bare `cad spec` / `cad help`.
- Rejected: a new short reference file instead of sections (two sources drift); tiktoken in
  the gate (Python dependency in a Rust gate; chars/4 is enough for a ratio budget).

## Result
- Session start (prompt + docs it names, chars/4): tasks 9034 → ~1150 tokens (budget 1730),
  modelmania 10016 → ~1570 (budget 2320). Checks: `crates/cad-cli/tests/token_budget.rs`.
- `cadai-modeling` SKILL.md 11050 → 4353 chars (dense card); `references/fillets.md` and
  `references/features.md` hold the rest on demand. `cadai-from-drawing` 3750 → ~1500.
- `cad spec <topic>` / MCP `spec` `topic=`: one section by section name, function name or
  alias (0.1–5.4k chars instead of 23.8k). Bare `cad spec` stays the full reference.
- Prompt no longer sends the agent to `cad spec` and `cad help`. MCP instructions point to
  the skill first instead of the full `spec`.
- Tool outputs unchanged: already terse (eval ≤ 50 tokens, errors ≤ 200).
- Limits: the effect on live sessions is unmeasured until the next bench run; the risk is more
  failed evals from less up-front reference (watch success and turns in `advantage.md`).
  Per-session attribution needs T148.
