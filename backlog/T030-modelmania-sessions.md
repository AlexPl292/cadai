---
id: T030
title: Run and report ModelMania sessions
status: done
priority: 9
depends: [T027]
---

## Goal
Run the T027 bundles in isolated sessions.

## Acceptance criteria
Run one supplied headless command per complete year in a fresh directory under a caller-supplied scratch root. Start with only the T027 bundle. Return stdout and elapsed time by year, clean up on success and failure, and identify year and stderr on nonzero exit.

## Research
T027 already validates input paths. Consume prepare directly so callers cannot inject absolute paths. Use a trusted scratch parent and exclusive directory creation. Separate process orchestration from live CLI configuration, sandboxing, scoring and baseline runs in T033. A working directory alone cannot restrict reads.

## Result
run_sessions stages each complete year, captures stdout and duration, and stops on the first failure. Three synthetic checks passed. Live benchmarking remains in T033.
