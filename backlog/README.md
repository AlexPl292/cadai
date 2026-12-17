# Backlog

One file per task: `TXXX-short-name.md`.
A task file must be self-contained: a fresh agent understands the goal and criteria without reading other task files. Do not write criteria as "use T030 and T039 for ...".

Format:

```markdown
---
id: T004
title: Boolean operations
status: ready        # ready | in-progress | done | blocked
priority: 4          # lower = earlier
depends: [T001]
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
