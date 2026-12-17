---
id: T048
title: Outer-loop live benchmark runner (scripts/bench.sh)
status: done
priority: 1
depends: []
---

## Goal
No live benchmark has run yet. Iterations cannot launch agent CLIs (constitution rule 9), so the runner is a script that the outer loop (`scripts/autopilot.sh`) runs between iterations. This task builds that script and proves it with a fake agent. The first real run happens when autopilot calls it.

## Acceptance criteria
- `scripts/bench.sh [--suite tasks|modelmania|all] [--limit N]` runs every job in a fresh temporary directory outside the repo:
  - Tasks corpus: jobs from `benchmark_jobs` (`bench/tasks/order.txt`), both backends (cadai, build123d).
  - ModelMania: every year with `benchmark_ready` phases in `bench/modelmania/manifest.json`; Phase 1, then Phase 2 as an edit of the Phase 1 model in the same session.
- The agent gets only the prompt (and the drawing files for ModelMania) plus the backend's docs/tools: for cadai the `cad` CLI/MCP, for build123d the oracle environment. References, `expected.json`, eval parts and answers are not reachable from the job directory.
- Agent command is configurable: `BENCH_AGENT=claude|codex|fake`. `fake` runs a script from `scripts/bench-fake-agent.sh` that writes a fixed result; tests use only `fake`.
- Each job has a timeout (`BENCH_TIMEOUT`, default 900 s) and records: pass/fail per scored metric, turns, tokens, wall time, final model source, error text.
- Results go to `bench/results/<date>-<suite>.json` through the existing report code (`publish_reports`, `session_report`, scoring in `cad-evals`); a summary line is printed (`tasks cadai X/N, build123d Y/N; modelmania phase1 A/B, phase2 C/D`).
- The script commits its own results: `chore(bench): <suite> results <date>`, only files under `bench/results/`.
- Tests (with `fake`): job isolation (no reference file under the job dir), timeout handling, result file shape, commit contains only `bench/results/`.
- After this task: set T012, T014 and the old runner tasks (T044, T045, T047) consistent with it; the Plan phase reads the newest `bench/results/*.json`.

## Research
Approach: the trusted host work lives in Rust (`cad-evals` bin `bench_run`): job preparation, isolation, timeout, measurement, scoring, publication. `scripts/bench.sh` only builds, calls `bench_run` per suite, prints the summary and commits. `scripts/bench-agent.sh` holds the agent command lines (claude, codex, fake).
- Job dir: a fresh dir under the system temp dir with only `prompt.md` (tasks) or the `prepare()` bundle (`bench/modelmania/<year>/task.md` + drawings). Removed after scoring.
- Agent output: `model.cad` / `model.py` (tasks), `phase1.*` and `phase2.*` (ModelMania, one session per year: Phase 2 edits Phase 1 in the same session).
- Measurement in a subprocess (an OCCT crash must not kill the run): `bench_run measure-cad <file>` for cadai, `BENCH_MEASURE` (default `oracle/measure.py` through `uv`) for build123d. Both print the `measure.py` JSON shape. Valid = BRep valid and one solid.
- Mass = volume (mm³) × manifest density (kg/m³) × 1e-6 g/mm³ per kg/m³. All complete years are in mm.
- Usage: Codex events through `codex_usage`; Claude `stream-json` through a new `claude_usage` (final `result` event; input = input + cache tokens); fake emits Codex events.
- Timeout: the agent runs in its own process group; on timeout the group gets SIGKILL.
- Failed jobs still get a row (all flags false, `error` text), because `publish_reports` requires the complete corpus.
- File names: kept the names the existing publishers and the Plan phase use: `bench/results/<date>.json` (tasks) and `bench/results/modelmania-<date>.json`. A suite whose file for today exists is skipped (publishers refuse to overwrite; one run per day is enough).
- `--limit N` caps the sessions of the whole run (autopilot always passes it, see `scripts/autopilot.sh`). A unit is one task or one ModelMania year with both backends (2 sessions). Limited runs rotate through the units with `bench/results/cursor.json` (written only after a successful run) and publish partial files of the same shape. A full run still goes through `publish_reports`.
- Measurement output is not trusted blindly: an `oracle` link in it is an error; `measure.py` sends the script's stdout to stderr, so prints do not corrupt the JSON.
- ModelMania scope: years with `status: complete` (both phases ready), as `summarize` requires. Phase-1-only years need a scoring shape change: follow-up task.
- `score_session`: a phase with `valid: false` and no `mass_g` scores false (a failed session has no measurement).

Rejected:
- Reuse `mania_inputs::run_sessions`: no timeout, one failed session aborts the run, report from agent stdout is not trusted.
- In-process measurement: an OCCT signal (T010 open) would kill the whole benchmark.
- Sandbox (container, chroot): not available on every host. The job dir has no reference; an agent that searches the disk outside the job dir is out of scope.

Edge cases: agent writes no model; model eval error; timeout; usage stream truncated (turns/tokens 0, error set); missing drawings (suite fails, the other suite still publishes); speaker-wall-mount has no single-solid reference (row with error; T012 scores it).

## Result
Built:
- `scripts/bench.sh` → `bench_run run <suite>` (`evals/src/bench.rs`): per session a temp dir with only the input, agent in its own process group with `BENCH_TIMEOUT`, host measurement in a subprocess (`bench_run measure-cad`, `scripts/bench-measure.sh` → `oracle/measure.py`), scoring with `score_solid` / `score_session`, publication, commit of `bench/results/` only.
- `scripts/bench-agent.sh` (claude, codex, fake), `scripts/bench-fake-agent.sh`, `scripts/bench-path/bench-python`.
- `claude_usage` for Claude `stream-json`; `oracle/measure.py` now prints `solids` and keeps script prints out of its JSON.
- 9 bench tests (fake agent, synthetic repo) + 2 oracle tests. Smoke on the real corpus with the fake agent: 2023 drawings and `uv` measurement work.

Deviations from the criteria:
- Result files keep the names the existing publishers and Plan use: `bench/results/<date>.json`, `bench/results/modelmania-<date>.json` (not `<date>-<suite>.json`).
- `--limit` caps sessions of the whole run and rotates (owner commit 7f1261a makes autopilot always pass `--limit 12`), so most files are partial. The Plan phase text now reads several recent files.
- ModelMania covers only complete years: T049.

Known limits:
- The ModelMania summary line counts cadai; build123d is in the JSON.
- The build123d measurement runs the agent's script in the measuring process, so a script can forge its output (e.g. print JSON and `os._exit`). The agent's `PATH` names the repo (`cad`, `bench-python`). Isolation is a clean job dir, not a sandbox.
- The timeout kills the agent's process group; helpers that start their own session survive.
- `speaker-wall-mount` gets a row with an error until T012 adds its checker.
