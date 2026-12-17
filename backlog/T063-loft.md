---
id: T063
title: Loft between profiles
status: done
priority: 6
depends: []
---

## Goal
Transitions between two cross-sections (a square base that becomes a round neck, a tapered
arm) need a loft. build123d `loft()`, CadQuery `loft()` and FreeCAD Loft are the known names.
cadai has no way to build such a solid today.

## Acceptance criteria
- `loft(profiles, ruled=false)`: a solid through two or more closed profiles on different
  planes, in list order. `ruled=true` joins them with straight (ruled) faces.
- `loft_add(part, profiles, ...)` joins the loft to a part, like `pad`. New faces get the
  statement name as tag.
- Analytic checks (provenance next to the values):
  - circle r 10 at z 0 to circle r 5 at z 20, ruled → frustum volume π·20·(100 + 50 + 25)/3.
  - square 20 at z 0 to square 10 at z 30, ruled, same orientation → frustum of a pyramid
    30·(400 + 200 + 100)/3.
  - three equal circles r 5 at z 0, 10, 20 → cylinder π·25·20 (smooth and ruled).
- Golden eval part from the oracle (build123d `loft`): a square-to-round transition.
- Negative checks with line/col and a hint: fewer than two profiles; two profiles on the same
  plane; a profile with a hole (unsupported, say so); a twisted result that fails BRepCheck
  gives an error, not a silent output.
- `cad spec` and the modeling skill mention it.

## Research
- build123d `loft` = `BRepOffsetAPI_ThruSections(solid=true, ruled)`, `AddWire` of each outer
  wire, default compatibility check (splits a circle to match a square's edges, orients the
  wires). cadai uses the same call. build123d also lofts holes (matched by centre distance);
  the task says holes are unsupported: cadai rejects them before the kernel
  (`Kernel::profile_holes`).
- Probe (build123d 0.10, OCCT 8.0.1): frustum ruled/smooth 3665.1914291880917 = π·20·175/3;
  pyramid frustum 7000.000000000001; three circles r 5 smooth 1570.79633 (default
  integration; ruled 1570.7963267948965 = 500π); square → circle valid, 7 faces.
- Finding: BRepCheck accepts wrong lofts. Sections on crossing planes (XY and XZ squares):
  volume 0, `is_valid` true. Sections on one plane: volume 0, valid. Sections that go back
  (z 0 → 20 → 10): valid, overlapping solid (5792 smooth, 4450 ruled). Twists (square
  rotated 45°/90°/180°, triangle 180°) all stay valid and correct. So the language checks
  the section order before the kernel:
  - each pair of neighbours: each section lies strictly on one side of the other's plane
    (sampled edge extent, `Kernel::extent`); both extents ~0 → "same plane", else "cross".
  - each middle section: previous and next sections lie on opposite sides of its plane,
    else the loft goes back (fold).
  - after the kernel: the volume must be > 0.
- Rejected: a pre-check with the bbox (too coarse for tilted planes); relying on BRepCheck
  (misses all three cases).
- Also `loft_cut` (as `sweep_cut`): pockets with tapered walls; cheap with `cut_some`.
- `rect` is corner-anchored by default (`center=false`); the checks use `center=true` or a
  plane origin.
- Golden part `square_round_transition`: plate + loft_add square 30 → circle r 8 over 30 +
  bore r 4. GK volume converges (1e-6/1e-9/1e-11 all 21572.84572964118; default
  integration 21572.84572964121). Cross-check: the loft alone is 21572.85 − 8000 +
  16π·35 = 15332.14 = 30·(900 + 64π + M)/3 with mixed area M = 432.2, between the
  geometric mean √(900·64π) = 425.4 and the arithmetic mean 550.5 — plausible for a ruled
  transition.

## Result
- Built: `loft(profiles, ruled=false)` [thru_sections, lofted, blend], `loft_add`, `loft_cut`
  over `BRepOffsetAPI_ThruSections` (build123d settings). New kernel queries `profile_holes`,
  `extent` (sampled signed distance range to a plane). Tags: statement name on every loft face.
- Section checks before the kernel: holes (not supported), same plane, crossing planes,
  a section that goes back (fold). After the kernel: BRepCheck (`checked()`) and a volume
  > 1e-9 · bbox volume.
- Checks: 21 language (20 first + 1 review check), 1 CLI, golden `square_round_transition`.
  Gate green, 24/24 evals, GBNF pytest 20/20.
- Known limit: the criterion "a twisted result that fails BRepCheck gives an error" is
  covered only by the shared `checked()` path. No probe (twists 45°/90°/135°/180°, triangle
  180°) gives an invalid loft, so no check exercises that path for loft. The wrong-but-valid
  cases that do occur (crossing, coplanar, fold) have checks.
- Not done: lofts with holes (build123d matches holes by centre distance), vertex end
  sections (a point apex).
