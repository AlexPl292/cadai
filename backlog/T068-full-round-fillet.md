---
id: T068
title: Full round fillet
status: done
priority: 4
depends: []
---

## Goal
Ribs and webs in drawings often have a full round top: the top face is replaced by a half
round tangent to both side faces (SOLIDWORKS "full round fillet"; ModelMania 2024 rib,
"Detail A"). cadai has no way to write it. A fillet of both top edges with radius = half the
width fails in OCCT ("BRepFilletAPI_MakeFillet did not finish"), and the error hint ("apply
`fillet` to the edges in groups") cannot help: the two fillets must meet. Radius 1.999 on a
width 4 works but leaves a sliver face and slows later steps (see T067). Found in the Plan of
2026-12-18 while modelling ModelMania 2024 Phase 1.

## Acceptance criteria
- New built-in `full_round(part, face)` (aliases to decide in research, e.g. `full_round_fillet`):
  the selected face is replaced by a round tangent to its two neighbour faces along the long
  sides. The round's faces get the statement name as tag. The result passes `BRepCheck`.
- Box 40 × 4 × 10 (`box(40, 4, 10)`), `full_round` on the top face: volume = 40·(4·8 + π·2²/2)
  = 1280 + 80π, bbox z max = 10 (analytic). The top has one cylinder face of radius 2.
- Sloped rib: a triangle on XZ extruded 4 thick and fused to a plate; `full_round` on its
  sloped top face gives a valid part whose volume matches the oracle (build123d: plate + rib
  with the top replaced by a cylinder of radius 2 along the slope, cut to the rib ends) to
  1e-6 relative; provenance next to the value.
- Negative checks: a face whose two long-side neighbours are not parallel planes at a
  constant distance (e.g. the top of a cylinder, or a tapered face) gives an error that names
  the face and says what is needed; not a panic and not a wrong solid. A selection of more
  than one face is an error at the argument.
- `fillet` of two edges of one planar face whose width equals 2·radius: the error hint names
  `full_round` instead of "apply in groups".
- Spec text (`cad spec`) and the modelling skill mention `full_round` with a short example.

## Research
- OCCT has no full-round fillet; `BRepFilletAPI_MakeFillet` with r = w/2 fails because the two
  blends consume the whole face. Reproduced on `box(40, 4, 10)` (two top edges, r 2) and on the
  sloped rib: "did not finish", hint "in groups".
- Chosen: boolean construction in the language layer, over existing kernel ops plus one new
  query `face_neighbours`. Face F (planar, outward n); side pair = two planar neighbours with
  antiparallel normals ±m, both ⊥ n, facing away from each other (a rib, not a slot), and F
  at least as long along t = n × m as the width w; smallest w wins. r = w/2, axis at depth r
  below F in the mid-plane, along t. Slab S = width w (exactly the side planes), depth r below
  F, F's t-extent plus a margin, clipped by the half-space of every other neighbour plane that
  contains F (ends, concave plate face). Result = part − (S − C), C = cylinder tagged with the
  statement name, so the round face carries the tag through the boolean history.
  Scratch check: `(box − slab) + (slab & cylinder)` on the box gives a valid solid, 6 faces,
  V = 1280 + 80π.
- Rejected: fillet with r slightly below w/2 (sliver face, slow later steps, see T067);
  a C++ "replace face" op (`BRepAlgoAPI_Defeaturing` removes, does not replace); prism of F
  as the slab (dips into the plate at a concave sloped end).
- Limits: the side faces must be planes; F must be ⊥ the sides; every other neighbour of F
  must be planar (used as a clip plane), otherwise an error names the face.
- Oracle: `evals/parts/full_round_rib/oracle.py` builds rib ∩ (below-axis region ∪ cylinder)
  then fuses the plate (a different construction); cross-checked by integrating the removed
  band (agrees to 6e-11).

## Result
- Built: `full_round(part, face)` (aliases `full_round_fillet`, `fullround`) as
  part − (slab − cylinder), slab clipped by the face's end planes; the cylinder carries the
  statement tag. Kernel query `face_neighbours`. Fillet of two parallel edges 2r apart that
  bound a roundable face: the error points to `full_round`.
- Numbers: box 40 × 4 × 10 → V = 1280 + 80π, one cylinder face R2. Golden `full_round_rib`
  (sloped rib on a plate) matches build123d in volume, area, bbox and exact topology
  (10 faces, 23 edges).
- Errors (naming the face): non-planar face, no parallel side pair, sides facing each other
  (slot), face wider than the side distance (merged tops), sides shallower than r, non-planar
  end neighbour, more than one face (at the argument).
- Known limits: the face must be ⊥ the sides; ends must be planar (a rib ending at a round
  boss is rejected); no concave full round (slot bottom). When a roundable pair is found, the
  fillet error skips the per-edge probe of T065.
