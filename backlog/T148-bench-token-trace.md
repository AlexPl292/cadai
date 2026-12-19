---
id: T148
title: Bench sessions keep a per-turn token trace, so token spend can be attributed
status: done
priority: 2
depends: []
---

## Goal
T131 could not say where live cadai sessions spend input tokens: bench sessions are not
persisted, and `bench/results` holds only session totals. Keep a compact trace of each session,
so a later plan sees which reads, retries or outputs cost the tokens (and whether the T131 cut
reached the live sessions).

## Acceptance criteria
- `bench_run` stores, per session, a compact trace from the stream-json events: for each tool
  call its kind (command name for Bash, e.g. `cad eval`, `cad spec`, `cad skills show`), the
  size in chars of its input and its output, and the cumulative input tokens of the API call
  after it.
- The trace goes next to the published result (one file per run, e.g.
  `bench/results/trace-<date>.json`), without model sources of the prompt or answers beyond
  what results already publish.
- A bin or report section sums per backend: chars read from docs (`cad spec`, `cad skills`),
  from tool outputs, and the number of evals; tested on a fixture stream with known sums.
- Tested with the fake agent (rule 9: no live session in the iteration).

## Research
- Sources. `bench_run` already parses each session's stdout events (`evals/src/bench.rs`,
  `Config::usage`) and drops the job dir after scoring. The trace is built from the same
  string: no new files in the job dir, no extra agent work.
- Claude (`--output-format stream-json --verbose`): main-agent `tool_use` blocks
  (`parent_tool_use_id` null; subagent calls are left out like their tokens in the `result`
  usage). One message can span several events with the same `message.id` and the same usage:
  count each id once. Token value of a call = cumulative `input_tokens + cache_creation +
  cache_read` over the main-agent messages up to and including the first new message after the
  call's message. On the recorded shape (fixture) the last value equals the `result` input total
  (4858), so the trace and the row agree.
- Codex (`exec --json`, what the bench runs): items carry the command and `aggregated_output`,
  but usage exists only on `turn.completed` (one turn = whole session). No per-call tokens →
  `input_tokens: null`. The Codex rollout (`~/.codex/sessions/.../rollout-*-<thread>.jsonl`)
  has `token_count` events with cumulative `total_token_usage` per API call; joining it needs
  a call-order match between two logs → follow-up task, not here.
- Code mode: a `tool_call` (`exec`) item only wraps the commands and file changes inside it, so
  the trace lists those actions (command, file change, MCP, web search, collab), not the
  wrapper. Items are deduplicated by id; the completed version wins.
- Kind: Bash/command → program of the command; for `cad`, the subcommand (`cad eval`,
  `cad spec`), and for `cad skills` one more word (`cad skills show`). Shell wrappers
  (`/bin/zsh -lc '...'`) are unwrapped; in `a && b | c` the first `cad` segment wins, else the
  first program that is not `cd`; `VAR=x` prefixes and paths (`/x/bin/cad`) are skipped. Other
  tools: the tool name (`Read`, `Agent`), `file_change`, `web_search`, `mcp:<server>.<tool>`,
  `collab:<tool>`.
- Sizes: Unicode chars. Input = the unwrapped command for commands, the query for web search,
  compact JSON of the input otherwise; a Codex file change has no content in the stream → 0.
  Output = tool_result text (string, or the text blocks of an array) / `aggregated_output` /
  MCP `result` JSON; none → 0.
- Privacy: the trace holds kinds and sizes only, no command text, prompt or model source.
- File: `bench/results/trace-<date>.json` = `{"sessions": [{suite, unit, backend, calls, error}]}`.
  A second suite run of the same date appends its sessions (result files are per suite; the
  trace is per date). `advantage` reads only `<stamp>.json` / `modelmania-<stamp>.json`, so the
  new file does not change it.
- Report: `trace_report <file>...` sums per backend: sessions, calls, evals (`cad eval`,
  `bench-python`), doc chars (outputs of `cad spec`, `cad skills ...`, `cad help`), other output
  chars, input chars.
- Rejected: storing raw event logs (large, holds model source and prompt text); a field per row
  in the result files (rows stay small; the advantage report does not need it).

## Result
- `evals/src/trace.rs`: `command_kind`, `claude_trace`, `codex_trace`, `summary`, `markdown`.
- `bench_run` writes `bench/results/trace-<date>.json` (`{"sessions": [{suite, unit, backend,
  calls, error}]}`) after each run; a later run of the same date appends, and a rerun of a
  session replaces its earlier entry. Call = `kind`, `input_chars`, `output_chars`,
  `input_tokens`. No command text, prompt or source (bench test checks it).
- `cad` kinds: known subcommands only (`eval`, `export`, `help`, `inspect`, `mcp`, `skills
  list|show`, `spec`); `--timeout <s>` skipped, `--help`/`-h` = `cad help`; other words → `?`.
- `trace_report <files>` prints per-backend sessions, calls, evals (`cad eval`,
  `bench-python`), doc chars (`cad spec|help|skills`), other output chars, input chars.
- Checks: `evals/tests/trace.rs` (11), `bench_run.rs` (full run, merge, rerun, file lists).
- Limits: Codex calls have `input_tokens: null` (no per-call usage in `exec --json`) → T153.
  Docs read with `cat` of a skill file count as `cat`, not docs. A session lost by a `task_row`
  error (job dir creation) has no trace entry.
