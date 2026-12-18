---
id: T095
title: No silent broken solid from a fillet over a shallow boss junction
status: done
priority: 2
depends: []
---

## Goal
A 20 thick web (an XZ outline extruded ±10 in Y) ends in a Ø50 boss 50 long (axis Y). The
outline's R200 arc meets the boss circle at about 7.6° (it is tangent to a circle of radius
24.75, as the T077 "1% narrower" hint advises). One `fillet` of R4 on all edges of web + boss
returns "valid, 1 solid", but the solid is broken: cadai reports 256000 mm³, the same solid
after a STEP round-trip measures 266173 mm³ (cadai's own OCCT), and the edge-length estimate
is about 263900. Booleans on it give wrong results (`part & half-space box` has a bbox outside
the box; the two halves of the mirror-symmetric part differ by 18758 mm³ in the full model).
Two statements (the concave boss junction edges first, then the rest) give a consistent solid,
264164 mm³, equal to its STEP round-trip. `BRepCheck_Analyzer` does not catch the defect, so
constitution rule "an invalid result is an error" is broken for this fillet. Found in a dry run
of ModelMania 2007 Phase 1 (offset link; red R4 on all web and boss edges).

## Acceptance criteria
Reproducer (the last statement):
```
web_prof = polyline([[0, 0], [0, 40], arc([4.466404287400401, 60.65651619904797], [17.067666459261233, 77.62261829752858]), arc([63.23952042935038, 107.90802176978134], [115.93309121027187, 124.41357722448787]), arc([144.75, 100], [118.11795903144825, 75.32166087856208]), arc([91.34672204830426, 65.98364162287164], [80, 40]), [80, 0], [0, 0]], plane=XZ)
web = extrude(web_prof, 20, symmetric=true)
boss = cylinder(25, 50, center=true).rotate(90, X).move(120, 0, 100)
body = web + boss
full = body.fillet(body.edges(), 4)
```
- No silent wrong solid: `full` is either an error at `fillet`, or a solid whose volume
  equals the volume of its STEP round-trip (`cad export` then STEP import, measured with the
  same kernel) within 1e-6 relative and lies within 1% of the edge-length estimate
  V_body − (1 − π/4)·4²·(L_convex − L_concave) (analytic; Research writes the lengths and the
  number; V_body is the analytic or measured volume of `body`, which has only planar and
  cylindrical faces).
- If `full` is an error: it names the shallow junction (a point within 0.5 of
  (115.9, ±10, 124.4) or (112.2, ±10, 123.8)) and the hint says to fillet the concave junction
  edges first in their own statement (contains "concave" and "first").
- The way of the hint works: the reproducer with
  `a = body.fillet(body.edges(created_by=boss) & body.edges(created_by=web), 4)` and
  `result = a.fillet(a.edges() - a.edges(created_by=a), 4)` is a valid solid whose volume
  equals its STEP round-trip within 1e-6 relative and lies within 1% of the same estimate.
- Second reproducer, same rule (no silent wrong solid): the two-statement model with this
  profile (tangent to a circle of radius 24 at the boss) today reports "valid, 1 solid" with
  volume −2406987765 and area 124375019 for `result` (its STEP round-trip: 263118.2):
  `web_prof = polyline([[0, 0], [0, 40], arc([4.565294762957869, 60.873130096444484], [17.427502400923856, 77.93458053225552]), arc([63.64966391672016, 107.66967283994254], [116.22034189128703, 123.70051021774091]), arc([144.0, 100], [118.45322245322245, 76.04989604989605]), arc([91.41762671916194, 66.35453149956057], [80, 40]), [80, 0], [0, 0]], plane=XZ)`.
  `result` is either an error at `fillet` or a solid that passes the two checks of the first
  criterion.
- No alarm: a fillet on a consistent solid keeps working. The two-statement model with this
  profile (tangent to a circle of radius 23 at the boss) is a valid solid whose volume equals
  its STEP round-trip within 1e-6 relative (today 261835.2 both ways):
  `web_prof = polyline([[0, 0], [0, 40], arc([4.699421105335631, 61.16264519875267], [17.914302072331566, 78.34720313783541]), arc([64.1916517167552, 107.34606346618963], [116.58806125983547, 122.74551986729179]), arc([143.0, 100], [118.87871581450653, 77.02734839476813]), arc([91.50492610837438, 66.84482758620689], [80, 40]), [80, 0], [0, 0]], plane=XZ)`.
  The existing fillet evals and tests stay green.

## Research
Chosen check: the largest edge or vertex tolerance of the fillet output, relative to the
radius. The broken outputs carry tolerances as large as the round itself:
- reproducer 1: 3.87 for R4 (ratio 0.97); the full ModelMania model: 11.66 (ratio 2.9);
  reproducer 2 (second statement): 5.6e8.
- every fillet in the test suite and evals that BRepCheck accepts: ratio at most 0.045
  (one case 0.089 for R2; next 0.0074); the good two-statement way: 0.0004–0.04.
- threshold: tolerance > radius / 4 rejects the output (margin ×5.6 above the largest good
  ratio, ×3.9 below the smallest broken one). The check uses the absolute output
  tolerance; a probe of the input tolerance must run before the build, because OCCT raises
  the tolerance of shared vertices and edges of the input too.
- A rejected output takes the same path as one that fails BRepCheck (corner-fillet fallback,
  then the edge diagnosis in cad-lang), so the existing hints apply.
Rejected:
- `BOPAlgo_ArgumentAnalyzer` (finds the self-intersections too) — a full self-interference
  run on every fillet costs much more than a tolerance scan.
- Volume vs STEP round-trip in the engine — file I/O on every fillet; used only as the test
  oracle.
- Mesh volume vs GK volume — mesh error (0.2%) is too close to the defect size in mild cases.
Edge-length estimate for the criteria: lengths from the outline geometry, V_body from
build123d (`crates/cad-lang/tests/oracle/shallow_junction_body.py`): 267245.6387396683 →
estimate 264112.07 (radius 24.75); 266217.1856329403 → 263081.24 (radius 24). The
two-statement way gives 264164 (0.02% off).

Leads from the dry run:
- Same-solid volume difference: in-memory `VolumePropertiesGK` 256000 vs STEP round-trip
  266173; face areas of analytic faces differ too (boss cylinder, R200 face), so pcurves and
  3D curves of the fillet output likely disagree. Candidate checks: a STEP-free rebuild
  (`BRepLib::SameParameter`/`ShapeFix` then re-measure), `BRepLib::CheckSameRange`,
  `BOPAlgo_ArgumentAnalyzer` (self-interference), or a volume from two independent
  integrations (GK vs a fine mesh). Pick one that is cheap on every fillet.
- `BRepCheck_Analyzer` reports valid on both the in-memory solid and the STEP copy.
- One statement: at rb = 24 the existing mixed-convexity error fires; at 24.5 and 24.75 it
  does not and the result is broken. Two statements: rb = 24.75, 23, 22 consistent; rb = 24
  broken in the second statement. With the hub (ModelMania model) rb = 24 two-step was fine.
- The STEP round-trip is a test oracle only (cadai's OCCT re-reads 3D curves); the in-engine
  check should not depend on file I/O.

## Result
- Kernel: a fillet output whose largest edge/vertex tolerance exceeds radius / 4 is
  rejected (corner fallback, then a clear error), like an output that fails BRepCheck.
- cad-lang: the mixed-convexity error names the points where concave and convex edges meet.
- Reproducer 1: error at `fillet` (5:13) naming the junctions (112.2228, ±10, 123.7595) and
  (115.414, ±10, 75.4242); hint: concave edges first. Following it: 264164, within 0.02% of
  the estimate 264112.07, equal to the STEP round-trip. Reproducer 2: error, no longer
  "valid" with volume −2.4e9. Full ModelMania 2007 model: the same concave-first error.
- Spec: one paragraph in the fillet section.
- Known limits: chamfers are not checked (no data). Reproducer 2 gets the sliver-face error,
  whose hint speaks of a cut wall although the sliver comes from the first fillet → T096.
