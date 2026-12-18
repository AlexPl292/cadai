---
id: T080
title: Full round of a rib with drafted sides
status: ready
priority: 4
depends: []
---

## Goal
A cast or moulded rib has drafted sides and a full round top (ModelMania 2024 Phase 2:
"add 5.0° draft", Detail C shows the drafted rib with its rounded top). `full_round` needs
parallel side planes, so it rejects a drafted rib ("no two of its neighbour faces are
parallel planes"). A fillet of both top edges cannot replace it. The round of a drafted rib
is the cylinder tangent to the top face (at its middle) and to both side planes.

## Acceptance criteria
- Reproducer (language test): plate `box(40, 20, 5)`; rib 30 long (x 5..35), 4 wide at the
  top, top at z = 15, centred at y = 10; both rib side planes drafted 5° about the top plane
  (wider at the bottom; the rib ends stay vertical); then `full_round` of the rib top.
  Result: valid single solid, volume 5412.5699 ± 0.01, one cylinder face of radius
  2.182617 ± 1e-5 made by `full_round`.
  Provenance (analytic): R = (w/2)·cos α / (1 − sin α) = 2.1826170 (circle tangent to the
  top line at its middle and to both side lines). Removed area per side = kite
  (centre, top middle, top corner, tangent point) − sector (90° − α)·R²/2 = 0.83160163.
  Volume = 4000 + 30 · (4 + 4 + 20 tan 5°)/2 · 10 − 2 · 30 · 0.83160163 = 5412.56989.
- Parallel sides keep the current result (the existing `full_round` checks stay green).
- Sides drafted by different angles, or not symmetric about the top: a clear error that
  names the face and the angles, not an invalid or wrong solid.

## Research
Filled in phase 2.

## Result
Filled when closing.
