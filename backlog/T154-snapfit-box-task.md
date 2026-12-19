---
id: T154
title: Bench task - snap-fit box and lid for a 50 × 26 mm PCB
status: done
priority: 2
depends: []
---

## Goal
ModelRift's agent comparison (https://modelrift.com/blog/cadquery-vs-openscad/) found the most
silent wrong geometry on a two-part snap-fit enclosure: deleted posts, misplaced slots, a
certified-clean export with non-manifold edges. Our bench has no two-part task. Add
`snapfit_box` so cadai and build123d run it in pairs and the scoring catches those errors.

## Acceptance criteria
- Task `snapfit_box` in `bench/tasks/` and `order.txt`: box and separate lid for a 50 × 26 mm
  PCB; walls 2, cavity clearance 0.4 per side, four M2 posts, a 9.5 × 3.5 USB-C cutout, a lid
  lip at 0.2 clearance, snap fits, five vent slots. Our own words, no blog text or STL; every
  open dimension fixed in the prompt so one exact answer exists.
- The prompt names one output file per part (like `speaker-wall-mount`), and the host scores
  each part: volume, bbox, face types against the oracle (build123d) with provenance, cross-
  checked with a formula where one exists.
- A check catches the blog's silent errors: a missing post or slot changes the scored volume,
  and the lid fits the box (lid lip inside the cavity with the stated clearance, no overlap:
  intersection volume 0 in the oracle's assembled position).
- Cross-check with the blog: box bbox 54.8 × 30.8 × 25.0 mm; note any difference.
- The harness runs the task with the fake agent in the checks.

## Research
- Blog T2 gives the PCB (50 × 26), walls 2, clearance 0.4/side, M2 posts, USB-C 9.5 × 3.5,
  lid lip at 0.2, snap fits, five vents, and the box size 54.8 × 30.8 × 25.0. Our fixed
  design reproduces that size exactly (50 + 2·0.4 + 2·2 = 54.8; 26 + 0.8 + 4 = 30.8).
- Fixed open dimensions: posts Ø5 z 2–7, pilot Ø1.6 4 deep (z 3–7; a hole down to the floor
  top would leave a disk coplanar with the floor), PCB holes 3.5 from the PCB edges; USB-C
  z 8.5–12 on the −X wall; lip 4 tall, 1.2 thick; snap = wedge bead (lead-in ramp, flat
  catch) 10 long on the lip, rectangular groove in the wall with 0.2 clearance on every side;
  vents 2 × 20 through the lid plate. No fillets: exact volumes and plane/cylinder faces.
- Oracle: box 10801.82 + 114.76π = 11162.349 mm³ (PLANE 33, CYLINDER 8), lid 3694.92 mm³
  (PLANE 44); both equal the formulas to 1e-15. Fit (oracle pytest `test_snapfit.py`):
  box ∩ lid = 0; a 0.19 shift in ±X/±Y keeps them apart, 0.21 overlaps; a 0.01 drop overlaps.
- Harness: a reference with `parts: [{name, oracle}]`; the agent saves one model file per
  part (`box.cad`/`lid.cad` or `.py`, each binding `result`), told via `BENCH_PARTS`. Row
  flags = AND over parts, plus a `parts` list with per-part flags; `source` joins the files.
  Assembled position in the prompt makes bbox meaningful and the fit well-defined.
- Golden evals `snapfit_box`, `snapfit_lid` (cadai models) show cadai can build both parts.
- Rejected: one file with both parts (cadai binds one `result`); host-side fit scoring of the
  agent's parts (criteria ask for the fit in the oracle; the bbox/volume per part already
  pin the position and the features).

## Result
- Bench task `bench/tasks/snapfit_box` (box + lid, assembled position), in `order.txt` after
  `l_bracket_countersunk`; 17 tasks, 34 jobs.
- Multi-part harness: `load_parts`, `BENCH_PARTS` → one model file per part, per-part scoring,
  row flags = AND, `parts` list in the row, `source` joins the files. Fake agent writes each part.
- Oracle: box 10801.82 + 114.76π = 11162.349 mm³ (PLANE 33, CYLINDER 8), lid 3694.92 mm³
  (PLANE 44), both = formula to 1e-15; box bbox = blog 54.8 × 30.8 × 25.0 (no difference).
  Fit (`oracle/tests/test_snapfit.py`): no overlap, 0.2 clearance in ±X/±Y, plate on the rim.
- Silent errors: a missing post (88.1 mm³) or vent slot (80 mm³) fails the volume score.
- Golden evals `snapfit_box`, `snapfit_lid`: cadai models (6 and 5 statements) match on the
  first eval.
- Limits: the host does not check the fit of the agent's own two parts (the per-part bbox and
  volume pin them); the oracle fit test runs in the oracle pytest, not in the gate.
