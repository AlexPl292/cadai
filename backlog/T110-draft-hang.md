---
id: T110
title: A draft of a crescent-shaped prism does not hang
status: ready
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
Options to weigh (not yet probed):
- Interruptible build: OCCT `Message_ProgressRange` / `Message_ProgressIndicator::UserBreak`
  with a deadline, if `BRepOffsetAPI_DraftAngle::Build` honours it.
- Build a drafted prism directly: for a prism with all side faces drafted about its bottom
  plane, the result is the ruled loft between the profile and `offset2d(profile, −h·tan a)`
  (sharp corners, kind "intersection"); this avoids `DraftAngle` for the common case.
- Run the draft in a child process with a deadline (heavier; last resort).

## Result
