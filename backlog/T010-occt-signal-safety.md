---
id: T010
title: OCCT hardware signals become Err
status: ready
priority: 10
depends: [T001]
---

## Goal
A crash inside OCCT (e.g. SIGSEGV on a degenerate input) must not kill the agent's process.
OCCT can turn hardware signals into `Standard_Failure` exceptions via `OSD::SetSignal`.

## Acceptance criteria
- `OSD::SetSignal` (or an equivalent) is installed once per process before the first kernel call.
- Test: a shim-only test hook that dereferences a null handle inside `guarded()` returns `Err` naming the signal; the test process keeps running.
- The setup does not break `cargo test` parallel threads (signal handling is per process).

## Research

## Result
