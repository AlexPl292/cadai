# Benchmark tasks

Real-world part prompts used to test cadai end to end (see backlog T009, T012).

Each task: `bench/tasks/<name>/`
- `prompt.md` — the task text exactly as a user gives it. Never edit it to make a task easier.
- `reference.json` — expected values with provenance and tolerance. External oracle: never derived from cadai.

Tasks:
- Run in `tasks/order.txt` order, from primitives through multi-feature parts to the mount. Give the agent only the prompt. For single solids use mm, relative volume tolerance 1e-6, absolute bbox tolerance 1e-5 mm per coordinate and exact surface counts. An `oracle` field resolves relative to reference.json to the build123d measurement beside its oracle.py. Primitive references include their formulas.
- Multi-part tasks (`snapfit_box`: box and lid in assembled position): `reference.json` has `parts: [{name, oracle}]`. The agent gets the part names (`BENCH_PARTS`) and saves one model file per part (`box.cad`, `lid.cad` or `.py`), each binding `result`. Each part is scored like a single solid; a row flag is true when it holds for every part, `parts` keeps the flags per part, and `source` joins the files under a `# <file>` line each. The oracle fit test (`oracle/tests/test_snapfit.py`) checks that the reference parts do not overlap and keep the stated 0.2 clearance.
- `speaker-wall-mount` — hard, real: tilted wedge with plane cut, peg with countersunk head, countersunk screw holes, recesses on a tilted face, fillets, shell open to the wall, embossed decor, mirrored variants, STL export. Owner-provided reference. The agent gets the six STL names from `reference.json` `outputs`; the host scores them with `check_speaker_mount.sh <dir>` (rules in `evals/src/speaker_mount.rs`). Its row scores `valid`, `volume`, `bbox`, `orientation` (pz, normal, face angle), has `face_types: null` and per-file `outputs`.

Live runs: `scripts/bench.sh [--suite tasks|modelmania|all] [--limit N]` (autopilot calls it between iterations).
- Every session runs in a fresh temp dir with only its input. The host measures the saved model, scores it and publishes `results/<date>.json` (task rows) and `results/modelmania-<date>.json`, then commits only `results/`.
- ModelMania runs every year with a scored phase: `status: complete` or `benchmark_ready.phaseN`. An unscored phase is `null` in the report and in `passed`, and the summary counts it out (`phase1 a/n1, phase2 b/n2`).
  A phase scores its mass answer, or its volume answer if it has no mass (years without material). Each year row has `tier` per phase (`official` | `community` | `null`); `summary_by_tier` counts each tier apart.
- `--limit N` caps the sessions; limited runs rotate through the units (one task or year, both backends) with `results/cursor.json`, so one file holds only that run's units. Read several recent files for full coverage.
- `BENCH_AGENT=claude|codex|fake`; tests use `fake` (`scripts/bench-fake-agent.sh`).
- Session cost fields (task rows and ModelMania reports): `input_tokens`, `output_tokens` (session totals), `turns` (Claude `num_turns`; Codex `exec` turns, always 1) and `tool_calls` (null without usage). `tool_calls` counts the agent's calls: Claude main-agent `tool_use` blocks (subagents are out, like their tokens); Codex `tool_call` items, or `command_execution`/`file_change` items when the build has no `tool_call` item, plus MCP, web search and collab calls.
- Traces: `results/trace-<date>.json` = `{"sessions": [{suite, unit, backend, calls, error}]}`, one entry per session (a second suite run of the same date appends). Each call has `kind` (`cad eval`, `cad spec`, `cad skills show`, a program, a tool name, `file_change`, `mcp:<server>.<tool>`, ...), `input_chars`, `output_chars` and `input_tokens` (Claude: cumulative session input through the next API call; Codex: null, its `exec` log has no per-call usage). No command text, prompt or source. Per-backend sums (calls, evals, doc chars, other output chars): `cargo run -q -p cad-evals --bin trace_report -- bench/results/trace-*.json`.
- After each run, `bench.sh` regenerates `results/advantage.md` and `results/advantage.json`: cadai vs build123d over all published runs, only units that both backends ran in the same run, per task/year-phase and per group (tasks, ModelMania by tier), with cadai / build123d ratios. It also rewrites the benchmark block of the root `README.md` (between `<!-- bench:begin` and `<!-- bench:end -->`) and commits it with the results; a test fails when the block and `advantage.json` differ. By hand: `cargo run -q -p cad-evals --bin advantage -- bench/results --readme README.md`.

Datasets:
- `modelmania/` — SOLIDWORKS Model Mania 2000–2026 (drawings fetched locally, official answers with provenance). See `modelmania/README.md`.
