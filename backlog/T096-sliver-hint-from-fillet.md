---
id: T096
title: Sliver-face fillet error fits a sliver made by an earlier fillet
status: done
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
The slivers are the R4 faces of `a` along the two 20 long junction lines (R200 face ∩ boss,
along Y): the faces meet at a shallow angle there, so the round is only 0.93 and 1.34 wide.
Their tags carry `a`, so the error can tell them from a cut-wall sliver (no round tag).

Ways tried in `cad eval` (R4 everywhere unless noted):
- Swap the order (convex edges on `body` first, then the concave junction edges):
  valid, 262962 (estimate 263081.24 from T095, 0.05% off). Chosen as the hint: it keeps the
  drawing's radii and works for any earlier round that leaves a sliver.
  Same result when the web is rounded before the union.
- First round R3.9 or R4.1, or the second R3.9: valid, but changes a drawing radius and
  works by chance (T095: at this profile even equal radii fail while 24.75 and 23 work).
  Rejected.
- A smaller radius alone (R0.4, the probe `small_fails` runs) fails too.

Approach: in the sliver branch of the fillet/chamfer diagnosis, if a sliver face carries the
tag of an earlier round statement (`self.rounds`), say that the sliver is a face that
statement made and give the swap; otherwise keep the cut-wall text (T075 checks).

## Checks
`crates/cad-lang/tests/sliver_from_fillet.rs`: error position (6, 12), names a sliver face
and `a`, no "cut wall"; follow-the-hint model valid, equal to its STEP round-trip within 1e-6
and within 1% of the T095 estimate 263081.24.

## Result
- cad-lang: when a sliver face next to a failed fillet/chamfer carries the tag of an earlier
  round statement, the error names that statement ("a face that `a` made") and the hint
  says to swap the order (this round first on the part that statement changes, then that
  round). Other slivers keep the cut-wall text.
- Reproducer: error at 6:12 naming slivers 0.9275 and 1.3432 wide and `a`. Following the
  hint: valid, 262962, equal to its STEP round-trip, 0.05% off the estimate 263081.24.
- Spec: one sentence in the fillet section.
- Known limits (review, no reproducer): mixed slivers (one from a round, one from a cut
  wall) get only the round text; the swap is proven for fillet after fillet only, not for
  chamfers.
