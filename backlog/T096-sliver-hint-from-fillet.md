---
id: T096
title: Sliver-face fillet error fits a sliver made by an earlier fillet
status: ready
priority: 4
depends: []
---

## Goal
A 20 thick web (XZ outline extruded ±10 in Y) ends in a Ø50 boss 50 long along Y; the
outline's R200 arc is tangent to a circle of radius 24 at the boss centre. Filleting the
concave boss junction edges first (R4) leaves narrow spline fillet faces at the junction
lines (width about 0.93 and 1.34). The second R4 fillet over the remaining edges then fails
with "the selected edges run along a sliver face ... Such a strip is left where a cut wall
passes just past the tangent line ... Move the cut wall". The model has no cut: the sliver is
a face of the earlier fillet statement. The error should say so and give ways that fit.

## Acceptance criteria
Reproducer (the last statement fails):
```
web_prof = polyline([[0, 0], [0, 40], arc([4.565294762957869, 60.873130096444484], [17.427502400923856, 77.93458053225552]), arc([63.64966391672016, 107.66967283994254], [116.22034189128703, 123.70051021774091]), arc([144.0, 100], [118.45322245322245, 76.04989604989605]), arc([91.41762671916194, 66.35453149956057], [80, 40]), [80, 0], [0, 0]], plane=XZ)
web = extrude(web_prof, 20, symmetric=true)
boss = cylinder(25, 50, center=true).rotate(90, X).move(120, 0, 100)
body = web + boss
a = body.fillet(body.edges(created_by=boss) & body.edges(created_by=web), 4)
result = a.fillet(a.edges() - a.edges(created_by=a), 4)
```
- `result` is an error at `fillet` that names the sliver face and the statement that made it
  (`a`), and does not say "cut wall".
- The hint gives a way that works; a check follows the hint and gets a valid solid whose
  volume equals its STEP round-trip within 1e-6 relative.
- The existing sliver checks (a cut wall just past a profile fillet tangent line) keep
  their message.

## Research
Filled in phase 2.

## Result
Filled when closing.
