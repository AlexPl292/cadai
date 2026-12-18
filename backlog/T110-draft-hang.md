---
id: T110
title: A draft of a crescent-shaped prism does not hang
status: done
priority: 1
depends: []
---

## Goal
A moulded part with a cavity around a core needs drafted cavity walls. The cavity tool is a
prism whose outline has convex arcs and a concave arc of the core (a crescent). `draft` on
such a prism hangs: the eval never returns, and an agent session stalls until its time
budget ends. OCCT's `BRepOffsetAPI_DraftAngle` loops; build123d's `draft` hangs the same way
(oracle OCCT, 30 s timeout), so this is a kernel defect that cadai must contain. An eval
must always return: a valid drafted solid, or an error that names the faces and a way out.

Found in a dry run of ModelMania 2005 Phase 2 (drafted cavity around a Ø27 core).

## Acceptance criteria
Reproducer A (hangs today at 3° and 3.1°; 2.9°, 3.01°, 4° work):
```
tool = extrude(circle(10) - circle(8, at=[12, 0]), 40)
result = tool.draft(tool.faces(type="cylinder"), 3, XY)
```
Reproducer B (hangs today at 3°; 2.9° and 4° work. The same profile without the
`& rect(...)`, two crescents in one prism, hangs at 2.9°, 3°, 3.01° and 4°):
```
plan = fillet2d(circle(90, at=[0, -75.125]) & circle(90, at=[0, 75.125]), 10)
tool = extrude(plan.offset2d(-5) & rect(40, 40, center=true).move(20, 0, 0) - circle(13.5), 40)
result = tool.draft(tool.faces(type="cylinder"), 3, XY)
```
- Each reproducer's eval returns within 20 s (test with a thread and a time limit, as in
  `crates/cad-lang/tests/mixed_convexity_loop.rs`).
- Reproducer B without the `& rect(...)` (two crescents) also returns within 20 s at 2.9°,
  3° and 4°.
- A at 3° and 3.1°: either a valid single solid whose volume matches the analytic value
  within 1e-6 relative, or an error. Analytic value: at height z, with s = z·tan(a), the
  section is circle(10 − s) minus circle(8 + s) at distance 12, so the volume is
  ∫₀⁴⁰ (π(10 − s)² − lens(10 − s, 8 + s, 12)) dz (circle–circle lens area; integrate
  numerically and write the provenance next to the value).
- An error (if the draft cannot finish) names the drafted faces, says that the kernel did not
  finish, and gives a way out that works on reproducer A (e.g. a nearby angle, or a ruled
  `loft` between the profile and its `offset2d` at the top). Error checks assert the hint
  text only where the way out is proven by another check.
- Regression: the gate's draft tests (`draft.rs`, `draft_fused.rs`, `draft_split_faces.rs`).

## Research
- Where it loops (`sample` on reproducer A): `Draft_Modification::Perform` →
  `GeomInt_IntSS` → `IntPatch_ImpImpIntersection` (cone–cone) → `IntPatch_TheSOnBounds` /
  `IntPatch_ArcFunction::Value`. No progress check in that loop, so a
  `Message_ProgressRange` with a user break cannot stop it.
- Drafting one face at a time does not help (r10 first hangs; r8 first fails validity).
- A boolean of the same cones works at once: `cone(10, 10 − k, 40) − cone(8, 8 + k, 40)
  .move(12, 0, 0)`, k = 40·tan 3°, gives 7894.15 = the analytic value (Simpson, 2·10⁵
  steps: 7894.152634280722; 3.1°: 7819.332606284253). So the way out is proven.
- Chosen: a watchdog around `mk.Build()`. A thread waits for the deadline; if the build has
  not returned, it sends SIGUSR2 to the building thread. The handler (armed only for that
  thread and only while `Build` runs) calls `Standard_ErrorHandler::Abort`, which jumps to
  the `OCC_CATCH_SIGNALS` already in place (`OCC_CONVERT_SIGNALS` is defined in build.rs)
  and arrives as an OCCT exception. The draft then fails with an error that names the faces,
  says the kernel did not finish within the limit, and gives the cone way out.
  Risk: the jump skips destructors and leaks the half-built state; if it lands while the
  build holds a lock (e.g. inside `malloc`), a later call can deadlock. Both happen only on
  the path that would otherwise run for minutes.
- Measured: reproducer A at 3° does finish without the deadline, after 9.5 min (correct
  volume). So it is not an endless loop, but far beyond any agent's patience.
- Rejected: a ruled loft between the profile and its offset (not exact: a sharp corner of
  two drafted arcs moves along a cone–cone curve, not a line, so the volume is off);
  a child process per draft (loses the draft history needed for tags; fork in a threaded
  test process can deadlock on locks held by other threads, i.e. new flakes).

## Result
- Built: `with_deadline` in the shim. `draft` builds under an 8 s deadline; past it, a
  watchdog thread sends SIGUSR2 every 50 ms and the handler jumps to the
  `OCC_CATCH_SIGNALS` around `Build`. The error names the faces, says OCCT did not finish in
  8 s, and gives the cone way out with the draft's own angle.
- Reproducers A (3°, 3.1°), B and the two-crescent profile now return in ≈ 8 s with that
  error. The cone way out gives the analytic volume (7894.152634280722, 1e-6).
- Checks: `draft_hang.rs` (5 tests, 00d7c15), review check `draft_hang_angle.rs` (2afd584).
- Limits: the drafted crescent is still not built by `draft` (the agent builds it from
  cones). Only `draft` has a deadline; other OCCT calls can still run for minutes. A jump
  that lands while the build holds a lock can deadlock a later call (see Research).
