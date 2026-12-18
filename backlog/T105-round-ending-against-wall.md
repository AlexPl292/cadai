---
id: T105
title: A round that ends against an obtuse wall works
status: done
priority: 3
depends: [T103]
---

## Goal
OCCT (and build123d) cannot round an open rim chain whose end meets a wall at an obtuse
angle: a pocket rim that runs into a hub or tube inside the pocket. SOLIDWORKS does it: the
round runs on until the wall cuts it. ModelMania 2020 Phase 2 ("R1 ALL RED FILLETS" on
channel arms around a Ø22 tube) needs it. T103 gives an error with a working construction
order; this task makes the fillet itself work. Second part of the split goal "pocket rim
fillets work there" (split once, in T103).

## Acceptance criteria
Reproducer A (flat plate, pocket circle R20 at x = 18 around a hub island R11):
```
plate = extrude(rect(80, 80, center=true), 12)
win = circle(20, at=[18, 0]) - circle(11)
p = plate - extrude(win.move(0, 0, 3), 30)
result = p.edges(min_z=11.5, radius=20).fillet(1)
```
- `result` is a valid single solid. Its volume equals the volume of the same part built the
  T103 way (round the rim on the pocket without the island, then add `cylinder(11, 9)`
  at z = 3): build123d oracle of that construction, 1e-6 relative. (The two constructions
  give the same solid: the round ends where the hub wall cuts it.)
- The same at x = 16.
- Reproducer B (ModelMania 2020 Phase 2 rims, the reproducer of T103): `rims.fillet(1)` gives
  a valid single solid with volume below the volume of `p`.
- Regression: rounds that work today give the same volume (the gate's fillet tests).

## Research
Leads from T103:
- Prototype (OCP): `BRepAlgoAPI_Defeaturing` removes the hub wall (the island goes away),
  the rim round then works; fusing `p − D` back gives a valid solid but leaves a groove
  where the rim runs on through the island. Restore `(D − rounded) ∩ H` too, where H is the
  material side of the removed wall's surface (solid cylinder r 11 here).

This iteration (probes in the shim, `/tmp`):
- Chosen: a fallback after the corner fallback in `edge_feature`. H = union of the material
  sides of the end walls (`wall_ends`, the core of T103's `end_walls`), bounded by the part's
  box; planes and cylinders only. Result = (F − H) ∪ (s ∩ H), F = the round on a part D
  that equals s outside H. Picked edges map to D by their middle point (history is not
  needed). Guards: no picked edge behind a wall; D differs from s only inside H; result
  valid, same solid count, tolerance ≤ r/4.
- D, in order: (1) `BRepAlgoAPI_Defeaturing` of the walls. Works for A (x 10..18, 22).
  (2) For B it fails silently: the hub faces in the pockets and the tube faces above the
  cone lie on one cylinder and touch; Defeaturing returns the input with warnings (now a
  failure: `HasWarnings`). Removing only the hub faces fails the same way. Drilling H out
  (s − H) alone rounds B only up to R0.88 (the rim then ends at the hole). Drilling H out
  and then defeaturing the hole walls (a simple through-hole feature) gives D for B: valid,
  19366 < p 19420.
- Rejected: remove walls by tag or adjacency (no rule separates hub and tube faces in B);
  cone walls (not needed here; drafted hubs are a follow-up).
- Limit found: a pocket whose side lies wholly inside the hub (rounded rectangle, side
  x = −2 inside R11) has no face for that side without the hub; Defeaturing cannot invent
  it, so the fillet still fails with the T103 diagnosis.
- T103 checks used A and B as failing inputs; T105 requires both to work → test-fix 9d987df
  (cone hub for one edge, the hidden-side pocket for several edges).
- Oracle x = 16: build123d 67760.60142134801; scipy quadrature 67760.60142126672 (1.2e-12).

## Result
- Built: kernel fallback `wall_fillet` (after `corner_fillet` in `edge_feature`). H = the
  material sides of the end walls (planes, cylinders). The part without the walls is
  Defeaturing of the walls, else s − H with the hole walls defeatured. Result
  (F − H) ∪ (s ∩ H); guards: picked edges stay ≥ r in front of the walls (64 samples, ends
  ± 4r skipped), D = s outside H, valid, same solid count, tolerance ≤ r/4.
- Reproducer A: x = 18 → 67365.2634, x = 16 → 67760.6014 (oracle, 1e-6). Reproducer B:
  valid, 1 solid, 19366 < p 19420.
- Checks: test-fix 9d987df (T103 inputs), d3b1f19 (3 checks, all red first), review check
  37cf2ae (red first: 67132.97 vs analytic 67130.68).
- Review: 1 major (an edge partly behind the wall lost part of its round and returned
  success), fixed by the sampled guard; 1 minor (test-fix proof in the journal), done.
- Limits: cone and other wall surfaces are not handled (→ T107). A picked edge that runs
  behind a wall makes the whole fillet fail with OCCT's generic error. A pocket side that
  lies wholly inside the hub cannot be rebuilt (T103 diagnosis stays). A failing fillet with
  end walls now costs extra booleans per try of the T103 bisection.
