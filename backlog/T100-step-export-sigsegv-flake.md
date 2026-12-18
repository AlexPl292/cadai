---
id: T100
title: Find the SIGSEGV flake in the STEP export test
status: done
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
- Plain runs do not reproduce it: the `export` test binary passed 200 of 200 runs one at a
  time (`for i in $(seq 1 200); do target/debug/deps/export-<hash> -q; done`) and 400 of 400
  runs with 10 processes at once (`seq 1 400 | xargs -P 10 ...`).
- Reproducer: 8 threads start together and each runs `export_step` + `import_step` of its
  own box. A fresh process crashes in 9 of 50 runs with 5 rounds (SIGABRT, SIGSEGV as
  `OSD_SIGSEGV`, or a failed `import_step`). The check
  `crates/cad-kernel/tests/export_threads.rs` runs this in 16 child processes (20 rounds) and
  failed in 10 of 10 runs before the fix.
- Root cause (lldb, `thread backtrace all` at the fault): thread A faults in
  `STEPControl_Writer::Write` → `IFSelect_WorkSession::SendAll` →
  `StepSelect_WorkLibrary::WriteFile` → `NCollection_Sequence<HAsciiString>::delNode`,
  while thread B runs `~STEPControl_Reader` → `~XSControl_WorkSession` →
  `NCollection_DataMap<AsciiString, Transient>::delNode` (TKXSBase). Each thread has its
  own shape, writer, reader and path; cadai shares nothing between them. The shared data is
  OCCT's process-wide translator state (the STEP controller, protocol and work library are
  static handles that every work session refers to; `Interface_Static` parameters are a
  global map). OCCT does not document `STEPControl_Reader`/`Writer` as thread-safe; its own
  `DE_Wrapper` guards loading with `GlobalLoadMutex()`. So the crash is in OCCT, not cadai.
- Chosen fix: one process-wide `std::mutex` in `shim.cpp`, held for the whole lifetime of
  every `STEPControl_Reader`/`Writer` (construction to destruction). STEP I/O is rare and
  fast next to modelling, so serializing it costs nothing measurable. Other kernel calls
  stay parallel. The test runs in parallel threads; nothing is made serial in the tests.
- Rejected: `--test-threads=1` for the export tests (hides a real crash for library users
  such as a server); a lock only around the first call (the fault also happens after
  earlier rounds succeeded, e.g. round 4, so it is not init-only).

## Result
- Built: `step_mutex()` in `shim.cpp`; `export_step` and `import_step` hold it for the whole
  reader/writer lifetime, taken outside `guarded()`.
- Check `export_threads.rs` (98ba938): red in 10 of 10 runs before the fix (4 of 16 child
  processes failed in a typical run).
- After the fix: 13 check runs = 208 stress processes, 0 failures. The reviewer ran the
  stress child mode 200 times, 4 at a time: 200 of 200 ok
  (`CADAI_T100_STRESS_CHILD=<i> target/debug/deps/export_threads-<hash> --exact
  step_export_and_import_from_many_threads_at_once --test-threads=1`).
- Cost: the check takes about 4 s (16 sequential child processes).
- Known limit: STEP I/O is serial across threads in one process; modelling stays parallel.
