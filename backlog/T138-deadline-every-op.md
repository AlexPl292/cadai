---
id: T138
title: Deadline on every kernel operation
status: in-progress
priority: 2
depends: []
---

## Goal
OCCT hangs are reported in every related repo, many still open (`docs/research-complaints.md`,
opportunity 1: CadQuery #1927, build123d #980 and #1354, FreeCAD #31457). cadai has a watchdog
(`with_deadline`) only for `draft` (T110). An eval must always return: extend the deadline to
every long-running kernel call (booleans, fillet, chamfer, shell, offset, sweep, loft, draft,
STEP/STL I/O, meshing).

## Acceptance criteria
- One deadline mechanism used by all these shim calls; a default per eval and an option to set
  it (CLI flag / MCP argument / language `timeout=` if natural). Decide in Research.
- A hit deadline is an `Err` naming the operation, its line/col, the elapsed time and a way out
  (simplify the input, change the parameter that matters for that op).
- Checks: rebuild at least two known hang cases from the cited issues (confirm each hangs in the
  build123d oracle with a 30 s timeout) → cadai returns an error within the deadline; the T110
  checks stay green; no measurable slowdown of the golden evals (time them before/after).

## Research
- Cited hang cases, run in the oracle (build123d 0.14.0, OCP) with `timeout 30`:
  - build123d #1354 (loft through the faces of two fused spheres): **hangs** (exit 124).
    A C++ probe of the same `BRepOffsetAPI_ThruSections(solid, not ruled)` on Homebrew
    OCCT 7.9.3 (cadai's kernel) also hangs (killed after 30 s). The language cannot reach
    it (loft takes planar profiles only), so the check runs at kernel level on the two
    faces as STEP files (`tests/oracle/sphere_union_faces.py`).
  - build123d #980 (negative extrude fuse): no hang (1.1 s). #687 sweep + fuse: no hang.
    CadQuery #1927 (union with a pinched profile, rebuilt in raw OCP, with and without
    `clean`): no hang. CadQuery #1488 (ellipse rings): no hang. CadQuery #1132 (Frenet
    sweep along a spline): no hang. These were fixed in OCCT 7.9/8.0 or need CQ-only input.
  - The second real hang is T110's draft (reproducer A, cone–cone intersection), confirmed
    in the oracle by T110. It joins the mechanism (the eval window caps its 8 s limit).
- The other operations have no known small hang input. A test hook
  (`testing::inject_hang(op)`) makes the next call of `op` spin inside its deadline guard,
  so each operation's own guard is tested, not a stand-in.
- Chosen: one **time window per evaluation**, not a limit per operation. An agent's cost is
  wall time per eval; per-op limits let an eval with N slow ops take N × limit. Default
  60 s (golden evals take ≤ 0.33 s each, 2.6 s all 25). `cad … --timeout <s>` and the MCP
  `eval` argument `timeout` set it. No language `timeout=`: the limit is a property of the
  run, not of the model.
- Mechanism: T110's `with_deadline` (watchdog thread, SIGUSR2, jump to
  `OCC_CATCH_SIGNALS`) runs every long shim call: booleans, fillet/chamfer, shell, 2D
  offset/fillet/boolean, extrude, revolve, sweep, loft, draft, STEP write/read, mesh. The
  window is a thread-local deadline in the shim; a Rust `deadline::Scope` sets it (an outer
  scope wins, so the CLI's `--timeout` covers eval + export). Remaining ≤ 0 → the op fails
  at once without starting. Nested guards (an op that calls another) run under the outer
  watchdog.
- Lock safety: the jump skips destructors inside the guarded body. The guard sits inside
  every `std::mutex` lock (`edge_feature_mutex`, `step_mutex`), so no shim lock is left
  held; OCCT-internal locks are the T110 risk (only on a path that would run for minutes).
- Error: the shim names the op, the limit, the elapsed time and a way out per op; Rust
  marks it (`KernelError::is_deadline`). The evaluator records the first hit of the window
  (`deadline::take_hit`): if a fallback swallowed it, the statement still fails with it.
  The message says how to raise the limit (`--timeout`, MCP `timeout`).
- Rejected: a child process per op (loses shape handles and tags; fork in a threaded
  process can deadlock); `Message_ProgressRange` user break (the T110 loop has no progress
  check, nor do many OCCT algorithms); a per-op default limit (see above).

## Result
(empty)
