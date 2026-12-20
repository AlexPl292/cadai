# Backlog

One file per task: `TXXX-short-name.md`.
A task file must be self-contained: a fresh agent understands the goal and criteria without reading other task files. Do not write criteria as "use T030 and T039 for ...".

`depends` and `touches` drive the parallel autopilot (`scripts/parallel-autopilot.sh`):
a task starts only when its `depends` are done, and two tasks with a common `touches` area
never run at the same time (their merges would conflict). Give both on every new task.
`scripts/backlog-graph.sh` shows the graph and what can run in parallel now.

`touches` areas: `cad-core`, `cad-kernel`, `occt` (third_party/occt, patches, build
scripts), `cad-lang`, `grammar`, `cad-cli` (CLI, MCP server), `cad-evals`, `evals` (golden
parts), `oracle`, `bench` (bench/, bench scripts), `docs` (README, docs/), `workflow`
(AGENTS.md, skills, scripts/autopilot*). List only areas the task edits in substance; the
task file and journal entry do not count. Prefer the narrowest honest list: a wider list
serialises more work.

Format:

```markdown
---
id: T004
title: Boolean operations
status: ready        # ready | in-progress | done | blocked
priority: 4          # lower = earlier
depends: [T001]     # tasks that must be done first: their code or results are needed
touches: [cad-lang, grammar]  # code areas the task changes (list below)
---

## Goal
Why this task exists, one paragraph.

## Acceptance criteria
- Machine-checkable statements. Each becomes a test or eval.

## Research
Filled in phase 2.

## Result
Filled when closing: what was built, numbers, known limits.
```
