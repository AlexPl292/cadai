---
id: T099
title: Shell error names a convex round not larger than the wall
status: done
priority: 4
depends: []
---

## Goal
A shell fails when the inward offset of a convex round (cylinder, torus tube, sphere with
the material inside) of radius r ≤ t collapses. The kernel shell then removes such rounds,
shells the sharp part and rounds it again. When that fallback also fails, the agent gets
"the thickness is likely too large", which is false. Two cases found in review:
- The open face is next to the R t rounds, so the rim is only t wide and the round R t
  cannot be made again.
- A convex cylinder that is not a fillet (a pin or boss of radius ≤ t) cannot be removed by
  defeaturing.

## Acceptance criteria
Reproducers:
```
b = extrude(rect(60, 40, center=true).fillet2d(4), 20)
result = b.shell(b.faces("<Y"), 4)
```
```
b = extrude(rect(60, 40, center=true).fillet2d(5), 20)
p = cylinder(2, 10).move(0, 0, 20)
u = b + p
result = u.shell(u.faces("<Z"), 4)
```
- Each `result` is an error (or a valid solid whose volume matches an analytic formula
  written in the check). An error names the round face (radius and place) and says that
  its radius is not larger than the thickness, and does not say "too large".
- The hint gives a way that works; a check follows it and gets a valid solid whose volume
  equals an analytic formula derived in Research.
- Negative: `extrude(rect(60, 40, center=true).fillet2d(4), 20)` shelled with thickness 25
  keeps the "too large" message (the walls really meet).

## Research
Probes (`cad eval`, before any change):
- Case 1 (open `<Y`, R4 corners) fails at every thickness: t = 1, 2, 3.9, 4, and with R4.5
  at t = 4. Rounded tops opened at `>Z` fail too (all edges R5 t 2; top edges R5 t 2; a
  cylinder with a R3 top round t 1). So the cause is not r ≤ t: MakeThickSolid fails when an
  open face joins a neighbour smoothly (G1 edge). The criterion "says that its radius is not
  larger than the thickness" would state a false cause for case 1. Case 1 error instead names
  the smooth edge between the open face and the round (round radius and place) and says the
  shell cannot open a face that joins its neighbour smoothly; no "too large". A real fix of
  such shells is a separate goal → T102.
- Case 2 (R2 pin, t = 4) is the r ≤ t cause: pin R2 t 1 and t 1.9 work, t 2 and t 4 fail;
  pin R4 t 4 fails, R4.5 and R5 t 4 work. The error names the pin cylinder (radius 2, place)
  and says the radius is not larger than the thickness 4.
- Way-outs, both work:
  - Case 1: cavity cut instead of `shell`:
    `b - box(52, 40, 12, center=true).move(0, -4, 10)` → valid, 25261.3.
    Formula: outer 20·(2400 − (4 − π)·4²) − cavity 52·36·12 (x ±26, y −20..16, z 4..16).
  - Case 2: shell the part without the feature, then add it:
    `b.shell(b.faces("<Z"), 4) + p` → valid, 21086.2. Formula: outer 20·(2400 − (4 − π)·5²)
    − cavity 16·(52·32 − (4 − π)·1²) (R5 − 4 = R1 inner corners) + pin π·2²·10.
- Negative: t = 25 on the R4 box opened at `>Z` must keep "too large". It has R4 rounds
  ≤ 25 too, so the round cause applies only when 2t is below the smallest bbox extent
  (otherwise the walls do meet).
Chosen: kernel `convex_round_radii` (per face, the shim's `convex_round_radius`) and
`shell_obstacle` (smooth open edge first, then a convex round r ≤ t that is not an open face,
only when 2t < smallest extent and a shell with t = 0.95 × the smallest such radius works,
so plain fillets that the T097 fallback remakes are not blamed). When an obstacle is found,
the kernel shell message drops the "too large" text, and eval names the obstacle and gives
the matching way-out.
Rejected: a real fix for case 2 by defeaturing the pin and fusing it back (the true shell
bulges the cavity under the pin, so the fused result is not the shell either; a hint is
honest); detecting case 1 by "round next to an open face" (fails for R4.5 too, which is not
r ≤ t).

## Result
- Built: kernel `convex_round_radii` (shim) and `shell_obstacle`; eval names the obstacle.
  - Smooth open face → "The open face joins the cylinder face (radius 4) at (28.5465,
    -18.5465, 10) along a smooth (tangent) edge …"; hint: cavity cut, with a box example
    for the picked face's axis.
  - Pin → "The convex cylinder face (radius 2) at (0, 0, 25) has a radius not larger than
    the thickness 4 …"; hint: shell first, then add it.
- Checks 06fc713 (5) + review check fef2b5a (1). Way-outs: 25261.3096 and 21086.22, both
  = formula within 1e-6. t = 25 keeps "too large".
- Known limits: a failing shell runs `shell_obstacle` twice (kernel and eval) and one trial
  shell at 0.95 r; error path only. Callers of `Kernel::shell` other than eval get no
  cause text when an obstacle is found. The real fix of smooth open faces → T102.
