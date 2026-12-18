---
id: T098
title: fillet2d error at a line-arc corner gives the real limit
status: done
priority: 5
depends: []
---

## Goal
`fillet2d` at a corner between a line and a convex arc fails when no circle of the radius
can touch both, even when both edges are long. The error says "an edge next to it is too
short for the radius", which is false and does not tell the agent which radius fits
(ModelMania 2006 dry run: R20 nose of a knob arm, both edges longer than 70).

## Acceptance criteria
Reproducer (arc circle through the three points: centre (6.4, −52.25), R = sqrt(6.4² + 84.25²)
= 84.4926..., computed from the points; bottom edge 92 long, arc about 70 long):
```
front = polyline([[-60, 0], arc([-30, 24], [0, 32]), [32, 0], [-60, 0]], plane=XZ).fillet2d(20, at=[-60, 0])
```
- The error at `fillet2d` does not say "too short" and names the largest radius that fits
  at that corner, r_max = 32 / (1 + 84.25 / R) = 16.0230... (derivation in Research; given
  to at least 2 decimals, rounded down so it fits; value from this formula, not from cadai).
  Changed in Research: the plan's value (R − 52.25) / 2 = 16.121 ignores the arc's end.
- A check uses a radius just below r_max (e.g. r_max − 0.05) and gets a valid profile.
- The existing "too short" message stays for a corner between two lines where an edge is
  too short (e.g. rect(10, 2).fillet2d(1.5)).

## Research
- Code: `fillet_profile` (`cpp/shim.cpp`) adds each corner to `BRepFilletAPI_MakeFillet2d`
  and throws one fixed "an edge next to it is too short" text on any failed `AddFillet`.
- Probe (cadai, before any change): 16.02 and 15.97 work; 16.025, 16.03, 16.07, 16.12, 16.2,
  20 fail. So the plan's limit 16.121 is wrong.
- Analytic limit. Fillet circle centre c = (x, r) (tangent to z = 0 from above), internally
  tangent to the arc circle (centre A = (6.4, −52.25), R = sqrt(6.4² + 84.25²) = 84.49274):
  |c − A| = R − r. The contact point lies on the ray A → c. Two limits:
  1. A tangent circle exists: r + 52.25 ≤ R − r → r ≤ 16.1214.
  2. The contact point lies on the arc (x ≤ 0, the arc ends at (0, 32)). At the arc end the
     ray direction is (0 − 6.4, 32 + 52.25) / R = (−6.4, 84.25) / R, so
     c_z = −52.25 + (R − r) · 84.25 / R = r → r = 32 / (1 + 84.25 / R) = 16.02302.
  The smaller one wins: r_max = 16.0230. The edge (the arc) does run out, but only because
  the fillet's contact moves along the curve as r grows; the old text gives no fitting
  radius.
- Chosen: when `AddFillet` fails at a corner with a curved edge next to it, find the largest
  radius that fits at that corner alone by bisection (fresh `MakeFillet2d` per probe, 2D, cheap),
  round it down to 2 decimals, and name it. Line–line corners keep the old text. If the full
  radius fits at the corner alone, the failure comes from fillets sharing an edge: say that.
- Rejected: an analytic r_max for each curve type (line/arc/spline mix): much code, and the
  arc-end limit shows the closed form is easy to get wrong; bisection uses OCCT's own test.
- Edge cases: a tiny radius that also fails (no value; say so); convex vs concave arc (the
  bisection does not care).

## Result
- Built: kernel `corner_fillet_failure` (`cpp/shim.cpp`). At a failed corner next to a
  curved edge, it bisects (50 steps, fresh `MakeFillet2d` per probe) for the largest radius
  that fits at that corner alone, rounds it down to 2 decimals, re-probes it, and names it.
  If the full radius fits alone, the text names the edge shared with the next fillet.
  Line–line corners keep the "too short" text.
- Reproducer: R20 → "The largest radius that fits at this corner is 16.02" (analytic
  16.0230). Half disc R5 probe: 2.49 (analytic 2.5).
- Checks 48de04f (3 tests; the error check failed first for the expected reason, the other two
  pass by design) and review check 75f2a71 (shared-edge branch, r = 3 on two arcs joined by
  a 2-long line).
- Known limits: if feasibility is not monotonic in the radius (not seen), the re-probe of
  the rounded value can fail, and the text then says no radius of 0.01 or more fits. The
  value is for the corner alone; fillets at both ends of a shared edge may need less.
