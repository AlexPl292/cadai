---
id: T010
title: OCCT hardware signals become Err
status: in-progress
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
- Homebrew OCCT 7.9.3 is built with `OCC_CONVERT_SIGNALS`: `libTKernel` exports
  `Standard_ErrorHandler::Callback::Callback()`, which the header makes inline otherwise.
  On Unix the OSD handler cannot throw from the signal handler. It calls
  `Standard_Failure::Jump()`, which `longjmp`s to the nearest `OCC_CATCH_SIGNALS` of the
  same thread; that point rethrows the `OSD_SIGSEGV` (or `OSD_SIGBUS`, ...) as a C++ exception.
- Chosen: compile the shim with `-DOCC_CONVERT_SIGNALS`, put `OCC_CATCH_SIGNALS` inside the
  `try` of `guarded()`, and call `OSD::SetSignal(OSD_SignalMode_Set, false)` once per process
  (C++ function-local static) at the start of `guarded()`, so before the first kernel call.
  The existing `catch (Standard_Failure)` then gives `OSD_SIGSEGV: ...` as `Err`.
- Floating-point traps stay off (`theFloatingSignal = false`): OCCT and our checks rely on
  NaN/inf propagation; traps would turn ordinary numeric code into errors.
- Handler chain is per thread (`Standard_ErrorHandler` records the thread id), so parallel
  `cargo test` threads do not cross-jump.
- Rejected: throwing from our own `sigaction` handler (undefined on Unix, unwinding through
  the signal frame); a forked worker process per call (cost and shape transfer).
- Edge cases / limits: `longjmp` skips C++ destructors between the fault and `guarded()`
  (memory leak on fault, acceptable). A fault outside any `guarded()` makes OCCT print
  "Abort" and `exit(1)` instead of a signal crash; Rust's own SIGSEGV handler (stack overflow
  message) is replaced. The test hook must hide the null from the compiler (volatile), else
  clang emits a trap (SIGTRAP) instead of a load.

## Result
