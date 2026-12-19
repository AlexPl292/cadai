---
id: T113
title: A shell of a rounded drafted cover returns within 10 s
status: done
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
- Measured (release, timers in the shim, `sample`): the shell itself is fast. `MakeThickSolid`
  at 1e-6 works at once: 0.06 s, hollow check 0.17 s; no retry or fallback runs. All other
  time is `metrics` on the result, which runs 3 times (shell result check, `not_split`,
  the summary), plus `volume`.
- Area (`face_area_precise`): offset faces (and one B-spline face) spend the whole
  200000-rule budget, 2–4 s each. Two causes, both noise with no relative accuracy to reach:
  (1) an edge whose pcurve is a constant-v B-spline (pole box v extent 1e-10 of a 48-wide
  v range): Green's ∮F dv is 1e-15 there, but the inner integrals along it (on the boundary
  row of the offset surface) never meet 1e-12 relative; (2) noise in the inner and outer
  integrands where the true values are tiny. After the budget runs out, the real edges get
  one rule: one face is 109.86219 instead of 109.86342 (1.1e-5), area at 10× budget differs
  by 5.2e-8 overall (R5).
- Volume (`VolumePropertiesGK`, eps 1e-9): 4.2 s on the R5 result, 2 s of it on two offset
  faces (eps 1e-7: 0.1 s). Not changed: R5 is in time without it, and a looser eps changes
  the volume precision of every part.
- Chosen: (a) skip an edge whose pcurve's v extent (bounding box of the poles) is at most
  1e-10 of the face's v range (the twin of the existing skip of horizontal lines); (b) an
  absolute floor next to the relative target: inner 1e-12 × mean |S_u × S_v| per unit u,
  outer 1e-10 (1e-12 on analytic faces) × the face's UV-box area per edge; the scale is a
  5 × 5 sample of |S_u × S_v|; (c) `OcctShape` keeps its metrics and volume once computed
  (the shape never changes after it is built).
- Each alone is not enough: (a) alone left R5 at 52 s; (a)+(c) without (b): 4 faces still
  spend the budget (R5 12 s); (a)+(b)+(c): R8 2.9 s, R5 7.9 s (release; debug the same,
  the time is in OCCT).
- Rejected: a smaller face budget (hides the noise, keeps the coarse estimates); a looser
  volume eps (see above); a cheaper solid count in `not_split` only (the summary still
  measures, the cache covers both).
- Area convergence check: the default-budget area must equal the 10×-budget area (1e-10).
  R8 passes it on the base (no inaccurate face), so the check uses R5.
- Review (major, confirmed): R5 at ≈ 8 s left little headroom under the 10 s limit; it failed
  once (12 s) with a second test run in parallel. Review check: R5 within 5 s (red at 8 s).
  Fix: the volume uses the area's Green integrator too (divergence theorem, flux of
  (r − c)/3 per face, c the bounding-box centre, floor scale = half diagonal × mean
  |S_u × S_v|; the face's UV orientation from ∬1). R5 7.6 → 2.5 s, R8 2.6 s (release).
  A first version with the field (0, 0, z − zc) failed the gate: T086 yoke 40991.3287 vs
  oracle 40991.2561 (1.8e-6 > 1e-6). The yoke's faces meet only within tolerance (their
  z-projected areas sum to −0.0031 mm², mirror-twin fillet faces differ), so the result
  depends on the field: moving zc by 7.3 moved it by 0.023. With (r − c)/3 (OCCT's GK
  form, a cone from c): 40991.2639 (1.9e-7 from the oracle, build123d `.volume`
  40991.2642), and moving c by 7.3 on all axes moves it by 4e-4.
  Rejected first: per-face `VolumePropertiesGK` with a looser eps on faces that add little
  (OCCT's eps is no reliable bound: R5 moved 3.5e-6) and the plane overload (33123.5 vs
  33125.4 at the same eps). OCCT's GK volume itself depends on the reference point by
  1.2e-6 on R8 (33125.395 vs 33125.356); the new R8 volume ≈ 33124.9 is near the T111
  `BRepGProp` eps value 33124.930 (oracle 33124.648, within the 1e-4 tolerance).
- Not changed: `oracle/measure.py` has the same area algorithm (T067) and may spend its
  budget on such faces too; it is not used by these checks.

## Result
- Cause: not the shell (0.3 s), but `metrics` on the result: noise-only integrands spent
  the area budget on offset faces, OCCT's GK volume took seconds there, and `metrics` ran
  3× per statement.
- Built: area skips constant-v spline edges and has absolute error floors; volume by the
  same Green integrator (flux of (r − c)/3); `OcctShape` keeps metrics and volume.
- Numbers (release): R8 10.6 → 2.6 s, R5 72 → 2.5 s; R5 area now equal at 10× budget
  (was 5.2e-8 off). R8 volume within 1e-4 of the oracle; T086 yoke 1.9e-7 from its oracle.
- Checks: 4 (`crates/cad-lang/tests/slow_shell.rs`), incl. review check R5 within 5 s.
- Limits: the volume of a B-rep whose faces meet only within tolerance still depends on
  the reference point at the 1e-8 level (yoke: 4e-4 mm³ for a 7.3 shift). The oracle's
  `measure.py` area has the old noise problem → T121.
