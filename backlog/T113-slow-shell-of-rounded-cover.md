---
id: T113
title: A shell of a rounded drafted cover returns within 10 s
status: ready
priority: 3
depends: []
---

## Goal
A shell of a drafted, sphere-topped cover with rounds takes 11–103 s in cadai, while the
oracle's OCCT (OCP 8.0.1) shells the same part (cadai's STEP) in under 1 s. An agent session
stalls on such an eval, and the bench's time budget ends sooner. Found in the T111 work
(ModelMania 2004 Phase 1 dry run: 28 s).

## Acceptance criteria
Cover (as in `crates/cad-lang/tests/shell_round_ends.rs`, `PART`):
```
plan = rect(100, 80).move(-50, -80, 0) & circle(60, at=[0, -20])
inner = rect(56, 60).move(-28, -60, 0) & circle(40, at=[0, -20])
b0 = extrude(plan, 60)
b1 = b0.draft(b0.faces() - b0.faces("+Z") - b0.faces("-Z") - b0.faces(">Y"), 12, XY)
band = b1 & sphere(130).move(0, 0, -95)
p0 = extrude(inner, 60)
p1 = p0.draft(p0.faces() - p0.faces("+Z") - p0.faces("-Z") - p0.faces(">Y"), 12, XY)
plateau = p1 & sphere(140).move(0, 0, -95)
base = band + plateau
c = base.fillet(base.edges(type="other"), R)
r6 = c.fillet(c.edges(min_z=4, min_length=12, max_y=-1) - c.edges(created_by=c), 5)
part = r6.shell(r6.faces("<Z") + r6.faces(">Y"), 3)
```
- R = 8 (today ≈ 11–15 s, release) and R = 5 (today ≈ 103 s): the eval returns within 10 s
  (release build), with a valid single solid or an error that says the shell did not finish
  in time and gives a way out proven by another check.
- R = 8: the volume stays within 1e-4 of the oracle 33124.64796989072
  (`tests/oracle/shell_round_ends.py`; tolerance reason in T111 Research).
- Research first: measure where the time goes (the first `MakeThickSolid`, the 1e-4 retry,
  `shell_without_small_rounds`, `shell_by_cavity`, the validity checks) before choosing a fix.

## Research
Filled in phase 2.

## Result
Filled when closing.
