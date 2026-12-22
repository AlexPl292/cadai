# cadai — agent instructions

cadai is an AI-native mechanical CAD engine: a Rust layer over the OpenCASCADE (OCCT) B-Rep kernel.
Agents (LLMs) are the primary users. Read `docs/vision.md` for goals and architecture.

The project is built autonomously by agents. A human does not review each step.
Quality comes only from the checks. Treat the rules below as hard constraints.

## How work happens

- One iteration = one backlog task, run by the `next-task` skill (`.agents/skills/next-task/SKILL.md`). If your tool does not load skills, read that file and follow it.
- Backlog: GitHub issues of this repo; task `TN` is issue `#N` (format in `backlog/README.md`). Use `gh`.
- Journal: `journal/LOG.md`, append-only. Read the last entries before you start.
- Autopilot: `scripts/autopilot.sh` runs iterations in fresh headless sessions until a stop condition.
- Parallel autopilot: `scripts/parallel-autopilot.sh` runs several iterations at once, each in its own git worktree (`../cadai-worktrees/w<k>`, branch `auto/w<k>`) on a different task. The script claims tasks, then rebases, gates and fast-forwards each branch into master. An iteration in a worktree never touches master or other branches. Several machines can run it at once: a machine labels the task it works on `host:<name>`; one machine (`ROLE=main`) integrates, plans and benches; the others (`ROLE=worker`) push finished tasks to `auto/done/*` branches, which the main machine integrates.

## Tool-neutral repo (Claude Code and Codex both work here)

- Shared instructions live only in `AGENTS.md`. `CLAUDE.md` just imports it; never put content there.
- Skills live in `.agents/skills/<name>/SKILL.md`; `.claude/skills/<name>` is a symlink to it. Add new skills the same way.
- Agent prompts (reviewer, ...) live in `docs/agents/*.md`. Tool-specific files (`.claude/agents/*.md`) are thin wrappers that point there.
- Scripts take `AGENT=claude|codex` where they launch an agent (`scripts/autopilot.sh`, `scripts/review.sh`).
- Never make a workflow step depend on a feature only one tool has without a fallback for the other.

## Constitution (no task and no workflow edit may weaken these)

1. **Checks before code.** Write the acceptance checks first. Run them and see them fail for the expected reason. Commit them before the implementation.
2. **Independent oracle.** An expected value comes from an analytic formula or from the oracle (`oracle/`, build123d/FreeCAD). Never take an expected value from cadai's own output. Write the provenance next to the value.
3. **Checks are immutable.** Do not change an expected value, loosen a tolerance, or skip/ignore a test to get green. Exception: the check is provably wrong. Then fix it in a separate commit `test-fix:` and write the proof in the journal.
4. **Green gate before every commit.** `scripts/gate.sh` must pass. Never commit red. Never use `--no-verify`.
   The only exception is the `test(TXXX)` commit of rule 1: fmt and clippy pass, and only the new checks of that task fail.
5. **Independent review.** Before the implementation commit, the `reviewer` agent reviews the diff against the acceptance criteria. Fix every confirmed finding.
6. **Honest status.** If a task fails after the attempt budget, mark it `blocked` with the reason. Do not mark it `done`.
7. **Small steps.** One task per iteration. If a task is too big, split it in the backlog and do the first part.
8. **No split treadmill.** A goal may be split at most twice. If the core of the goal is still not done after that, mark it `blocked` with the reason and do not create another task with the same goal. Before creating a task, check that no `ready`, `in-progress` or `blocked` task has the same goal.
9. **No nested agents.** An iteration never launches another agent CLI (`claude`, `codex`) except the reviewer. Live benchmark sessions run in the outer loop: `scripts/bench.sh`, started by `scripts/autopilot.sh` between iterations. Iterations build and test the harness with a fake agent command and read the results from `bench/results/`.
10. **Fair benchmark.** The paired benchmark measures the product (engine, language, CLI, skills, MCP), not the harness. Session prompts are the same text for every backend, except the tool name and how its own docs load. Every other difference is listed in `bench/README.md` (Session prompt). A task never improves cadai's score by a cadai-only change to the harness or its prompt.

## Engineering rules

- Rust stable, Cargo workspace. `cargo fmt`, `cargo clippy -D warnings`.
- Every geometric operation validates its result (`BRepCheck_Analyzer`). An invalid result is an error, never a silent output.
- No check depends on the machine's load. `scripts/gate.sh` sets `CADAI_LIFT_TIME_LIMITS=1`: every time limit that no caller sets never runs out (`cad_kernel::deadline::limits_lifted`). A new wall-clock limit in product code reads that switch. A check that tests a limit forces it (an explicit `Scope`/`--timeout`, `testing::set_limits_lifted(Some(false))` on its thread, or a test hook).
- No panics across the FFI boundary. OCCT exceptions become `Result::Err` with a clear message.
- Error messages are written for an LLM reader: what failed, where (line/col for DSL), what to try.
- Checks do not depend on wall-clock time or machine load: the gate gives the same result on a busy machine. A product time limit is either counted in work steps or set by the check (a test hook); a check that tests the limit itself forces it. A check never compares a measured time (wall or CPU) with a fixed limit: it counts work or waits with `testing::HANG_GUARD` (`docs/development.md`, Checks and time; `checks_without_clocks.rs` scans the tests).
- Comments describe the current code, not its history.
- Edit files directly; do not write scripts that edit files.
- An iteration never runs `git push`. Only the outer loop scripts (`scripts/autopilot.sh`, `scripts/parallel-autopilot.sh`) push master to `origin` (public GitHub repo), after a commit lands on master, and `auto/done/*` branches of worker machines.
- Never `git reset --hard`, never force-push, never rewrite published history.

## Commits

- Conventional prefix + task id: `feat(T004): boolean ops with validity check`.
- Types: `test`, `feat`, `fix`, `refactor`, `docs`, `workflow`, `test-fix`, `chore`.
- End every message with:
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`
