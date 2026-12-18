---
id: T100
title: Find the SIGSEGV flake in the STEP export test
status: ready
priority: 3
depends: []
---

## Goal
During the T097 review a full `scripts/gate.sh` run failed once in
`crates/cad-kernel/tests/export.rs` `step_round_trip_cylinder` with "OCCT raised
OSD_SIGSEGV" in `export_step`. The test then passed 5 of 5 alone and the full gate passed.
A flaky gate wastes iterations and can hide a real memory defect (shared OCCT state across
test threads, e.g. the STEP writer's static interface data).

## Acceptance criteria
- A reproducer: a command that shows the crash in at least 1 of N runs (e.g. the export
  tests in parallel threads, repeated), with N written in Research. If no reproducer is
  found after 200 full runs of the export tests, write that in Research with the commands.
- Root cause written in Research; the fix makes the reproducer pass in 200 of 200 runs.
- No check is skipped, loosened or made serial-only without the proof in Research that the
  crash is in OCCT and not in cadai.

## Research
Filled in phase 2.

## Result
Filled when closing.
