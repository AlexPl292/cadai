---
id: T107
title: A round that ends against a conical (drafted) wall works
status: done
priority: 4
depends: [T105]
---

## Goal
T105 rounds a rim that ends against an obtuse plane or cylinder wall (a hub inside a
pocket). Cast and moulded parts have drafted hubs: the wall is a cone, and the fillet
still fails (T103 diagnosis). The fallback needs the material side of a cone.

## Acceptance criteria
Reproducer (the input of T103's test-fixed single-edge check):
```
plate = extrude(rect(80, 80, center=true), 12)
p0 = plate - extrude(circle(20, at=[18, 0]).move(0, 0, 3), 30)
p = p0 + cone(13, 11, 9).move(0, 0, 3)
result = p.edges(min_z=11.5, radius=20).fillet(1)
```
- `result` is a valid single solid with the build123d volume of the same part built by
  rounding the rim of `p0` first and then adding the cone (oracle, 1e-6 relative).
- T103's check `round_ending_against_the_hub_wall_names_the_wall` uses this input; it needs
  a new failing input in a `test-fix` commit (e.g. a sphere or torus wall), with the proof.
- Regression: the gate's fillet tests.

## Research
- Oracle: `rim_before_hub.py` with `HUB=cone` → 67664.87645813804 (build123d, GK). Formula
  cross-check (scipy, no OCCT): 76800 − (9·π·400 + 27.268848) + cone ∩ pocket 2196.887237
  + cone ∩ round region 4.991622 = 67664.87645856 (6e-12).
- Approach: `material_side` gets a cone branch (shared with the cylinder: radius
  r0 + v·tan(semi-angle), the rod stops at the apex, depth scaled by cos(semi-angle)).
- Probes found two defects on the way:
  - the radius at the apex came out ~1e-15, and `BRepPrimAPI_MakeCone` rejects it
    ("negative or too small radius"); radii ≤ Precision::Confusion() snap to 0.
  - the final fuse (F − H) ∪ (s ∩ H) is a valid General Fuse (67664.87634), but
    UnifySameDomain throws "Courbes non jointives" while it merges the shared cone faces.
    `boolean_shapes` now treats a throwing merge try like an invalid one (falls back).
- Test-fix input for T103: a sphere hub, centre (0, 0, 3), R sqrt(202), cut to z 3..12;
  at z = 12 it is R11, so the end points stay; it still fails with the T103 diagnosis.

## Result
- Built: cone walls in `material_side`; exception-safe merge in `boolean_shapes`.
- Reproducer: valid, 1 solid, 67664.87634 vs oracle 67664.87646 (1.7e-9).
- Checks: test-fix f7bc225 (T103 input → sphere), 736f107 (1 check, red first).
- Review: no major; 1 minor (test-fix proof in the journal) → done.
- Limits: sphere, torus and free-form walls still give the T103 diagnosis. The result
  keeps the cone split into 4 faces (merge skipped).
