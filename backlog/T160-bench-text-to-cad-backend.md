---
id: T160
title: Bench backend text-to-cad (build123d + its agent skills) as a third competitor
status: done
priority: 2
depends: []
touches: [bench, cad-evals, oracle]
---

## Goal
text-to-cad (https://www.texttocad.dev/, GitHub earthtojake/text-to-cad, MIT, ~29k stars)
is the most popular agent CAD kit: skills and a `cad` CLI for Claude Code, Codex and others,
parts as build123d scripts on OCCT, warm worker server, STEP/STL/3MF/GLB/DXF export, slicing
through OrcaSlicer. It publishes no benchmark. Our bench compares cadai with bare build123d;
text-to-cad is build123d plus a tuned agent harness, so it is the stronger baseline. Beating
it is the real claim for the README.

This task is the first part (split in Research): the backend in the tasks suite. The
advantage report against each competitor is T165; ModelMania for text-to-cad is T164.

## Acceptance criteria
- A third bench backend `text-to-cad`: the agent session gets text-to-cad installed at a
  pinned release and plugin commit; every task row of the backend records them
  (`backend_version`). The task prompt (`prompt.md`) is the same as for the other backends.
  Scoring, references and tiers are unchanged.
- The session saves the model script as `<stem>.py` and exports the part as `<stem>.step`
  (text-to-cad scripts do not bind `result`); the host measures the STEP with the oracle
  (`oracle/measure.py` takes a `.step` file) and keeps the script as the row `source`.
- Name clash: text-to-cad installs a CLI called `cad`, as cadai does. Each backend session
  runs with its own PATH: every directory with a `cad` leaves the PATH, the other programs
  of those directories stay reachable, and only the backend's own `cad` dir is added (none
  for build123d). A fake-agent check proves the cadai session sees only cadai's `cad`, the
  text-to-cad session only text-to-cad's, and build123d none, also when the inherited PATH
  holds both.
- `bench.sh --backends cadai,build123d,text-to-cad` (default stays `cadai,build123d`):
  task rows carry the backend, one row per task and backend in list order, the summary line
  counts every backend, and `--limit N` takes `N / <backend count>` units. A bad list gives
  a usage error. ModelMania with text-to-cad gives a clear error (T164).
- The advantage report leaves text-to-cad rows out without an error (T165 reports them).
- Harness checks run with the fake agent (rule 9): three backends, PATH isolation, rows.

## Research
Sources: the repo at tag `v0.11.30` (commit `5ee29e3b846ac38c213a012f77926c92edc8de8a`,
2026-12-15, newest tag on 2026-12-20): `README.md`, `docs/install.md`,
`.claude-plugin/plugin.json`, `codex.mcp.json`, `skills/cad/`.

Install as the docs describe, but per session, not global:
- The docs install `cad` with `uv tool install cad` (PyPI package `cad`, pinned form
  `cad==X`) and the plugin per agent app (`claude plugin install text-to-cad@earthtojake`,
  `codex plugin add ...`). A global plugin install would reach the cadai and build123d
  sessions too and change the owner's own agents. So: `scripts/bench-text-to-cad.sh`
  installs `cad==0.11.30` with `UV_TOOL_DIR`/`UV_TOOL_BIN_DIR` into a bench-owned home
  (default `~/.cache/cadai-bench/text-to-cad`; a `version` file holds the pin, and a
  different pin reinstalls) and fetches the plugin files at the
  pinned commit there (run-time install, nothing vendored, so no license notice needed;
  skills are MIT, `skills/*/LICENSE`).
- Claude: `claude --plugin-dir <home>/plugin` loads the plugin for that session only (the
  same manifest as the marketplace install). Codex has no per-session plugin flag: the
  session links the plugin skills into `.agents/skills/` of its job dir (Codex reads repo
  skills from the working dir). Codex then misses the plugin's MCP server (`codex.mcp.json`,
  `cad mcp`); the `cad` CLI covers the same verbs.
- Env per session: `DO_NOT_TRACK=1`, `CAD_TELEMETRY=0` (telemetry off, docs "What it
  sends"), `CAD_UPDATE_CHECK=0` (no self-update; a `cad==X` pin is also left alone).
- The first model build fetches the kernel (OCP + build123d; docs say ~620 MB, measured
  686 MB in cad's cache). The installer builds one box, so no session pays the download.
- cad keeps state, cache and server dirs in the user's default places (on macOS
  `~/Library/Application Support/cad`, `cad-engine`, `~/Library/Caches/cad`); the env vars
  `CAD_STATE_DIR`, `CAD_CACHE_DIR`, `CAD_ENGINE_DIR` move them into the home. A model
  needs a running server (`cad server start`); `cad run` fails without one ("the cad
  server is not running: run `cad server start`").
- text-to-cad pins `build123d>=0.13.0,<0.14`; our build123d backend has 0.14. Same OCCT
  family; scoring is on the exported solid, so the version gap only changes what the agent
  can call.

Output and scoring:
- A text-to-cad model is a `@model`-decorated function run through `cad run`/its server,
  not a script that binds `result`; `oracle/measure.py` cannot run it. The skill exports
  with `cad model export <id> part.step` or `@step("part.step")`. So the session writes
  `model.py` + `model.step`; the host measures the STEP with `measure.py` (build123d
  `import_step`), the same measurer as the build123d backend. STEP keeps the B-Rep face
  types, so all four flags stay comparable. Speaker mount: STL outputs as for the others.

Context cost at start: Claude lists 9 skills (name + description, 3.7 kB ≈ 0.9k tokens).
`skills/cad/SKILL.md` is 15.3 kB (≈ 3.8k tokens) on first use; its references are 13–15 kB
each, read on demand.

PATH isolation: on this machine `uv tool install` puts `cad` in `~/.local/bin`, beside
`claude`, `codex` and `uv`. Removing that dir alone would lose the agent CLI. So
`bench-agent.sh` drops every PATH dir with a `cad`, links every other program of those
dirs into a session bin dir (beside the job's `work/`), then prepends the backend's `cad`
dir. cadai's dir comes from `BENCH_CADAI_BIN` (bench.sh: `target/debug`); today bench.sh
puts it on the PATH of every session, so build123d sessions saw cadai's `cad`.

Rejected:
- Global `claude plugin install`: leaks into the other backends and the owner's setup.
- Measuring the STEP with cadai's kernel: the build123d backend uses the oracle; the same
  measurer for both build123d-based backends keeps them comparable.
- Vendoring the skills: the task asks for run-time install; it also needs the MIT notice.

Split (rule 7; this is split 1 of the goal): the advantage report vs each backend and the
README (T165); ModelMania sessions and their publication format for a third backend (T164).

Edge cases: a missing `.step` with a present `.py` (row error, source kept); a `--backends`
list with an unknown name, a duplicate or no cadai (usage error: every report is cadai vs
another backend); the inherited PATH with a `cad` in the same dir as the agent CLI.

## Result
Built (tasks suite):
- `bench.sh --backends cadai,build123d,text-to-cad` (default unchanged). `bench_run check`
  validates the list and suite before any install. Unit = one session per backend; the
  summary counts every backend.
- `scripts/bench-text-to-cad.sh`: pins `cad 0.11.30` + plugin commit `5ee29e3`. Installs
  into `~/.cache/cadai-bench/text-to-cad` (state, cache, engine dirs inside), runs a
  warm-up box, is idempotent, and refuses a foreign non-empty dir. A real run: 8.7 s
  install, plus a 39 s first build that fetches the 686 MB kernel.
- `bench-agent.sh`: per-session PATH (dirs with a `cad` dropped, other programs linked),
  Claude `--plugin-dir`, Codex `.agents/skills` link, telemetry/update off, server stop
  after the agent.
- Host: text-to-cad measured from `<stem>.step` via `oracle/measure.py` (new STEP input),
  `source` = `<stem>.py`, `backend_version` = the pin. `advantage` and `bench_failures`
  skip text-to-cad rows.
- Smoke (no agent): a text-to-cad `@step` box 10×20×30 → oracle 6000 mm³, 6 planes.

Limits:
- No live agent session ran (rule 9). The first `bench.sh` run with text-to-cad is the
  real proof: the Claude plugin load and the Codex `.agents/skills` discovery outside a
  git repo are not checked.
- Codex sessions miss the plugin's MCP server.
- A session killed at its timeout leaves its cad server running; the next session reuses it.
- The advantage report and README do not show text-to-cad yet (T165). ModelMania: T164.
