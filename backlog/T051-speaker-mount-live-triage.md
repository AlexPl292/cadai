---
id: T051
title: Speaker wall mount - triage of the first live run
status: done
priority: 10
depends: [T012]
---

## Goal
The speaker wall mount (`bench/tasks/speaker-wall-mount/`) is the first end-to-end acceptance test of cadai. The host now scores it: `scripts/bench.sh` (outer loop, constitution rule 9) gives a fresh agent session `prompt.md` and asks for six STL files (`Mount_{Shell,Skel,Full}_{A,B}_v3.stl`); `bench/check_speaker_mount.sh` compares them with `reference.json` (valid closed solid, volumes, peg-centred bbox, top-plane pz/normal/angle, 3 %). This task reads the first published result and turns what cadai lacked into backlog tasks.

Blocked until `bench/results/<date>.json` holds a `speaker-wall-mount` row with `"backend": "cadai"`. The Select phase (`next-task` skill, step 0) sets this task `ready` when such a row exists. An iteration never runs the session itself.

## Acceptance criteria
- The journal entry names the result file and date, and records turns, input/output tokens, wall time, the four flags (`valid`, `volume`, `bbox`, `orientation`) and each per-file `error` of the cadai row (and the build123d row for comparison).
- Every cadai failure is classified as an engine defect, a missing cadai feature, or an agent mistake, with the evidence (row `error`, `source`) in the journal.
- Every missing cadai feature or defect becomes one new backlog task with machine-checkable criteria, unless an open task already has that goal (rule 8).
- `prompt.md` and `reference.json` stay unchanged (rule 3).

## Research
- Result file: `bench/results/2026-12-18-1554.json` (2026-12-18). It is the only file with a `speaker-wall-mount` row; `2026-12-18.json` has none.
- Skeleton is the only failure, in both backends, in opposite directions: cadai 74.45 cm³ (+10.6 %), build123d 61.95 cm³ (−7.9 %), reference 67.3 cm³ (3 % tolerance).
- The prompt gives the skeleton only as "пластина 3 мм и 4 стойки Ø16" (plate 3 mm, 4 posts Ø16). It does not place the posts. The skeleton volume depends mostly on the post positions: the top plane rises from z 44.7 to 95.6 across the footprint, so one post adds 9–19 cm³.
- cadai agent design: plate 3 mm under the top face, posts at (±18, −50) and (±18, 20), plus two Ø16 screw bosses 17 mm deep under the face. build123d agent: plate 3 mm, screw bosses through the full height at y −35 and 15, posts at (±18, −51). Both are valid readings.
- Engine check (independent of cadai): the cadai agent's `frame` (skeleton before holes, peg, relief) evaluated in cadai gives 77364.6 mm³. Analytic: slab = footprint area (54·90 − 4(36 − 9π)) × 3/(cos 15.259° cos 36.875°) = 18772.1; posts = π·8²·(Σ plane height at the 4 centres − 4 × slab height) = 53319.5; bosses = 2π·8²·(17 − slab height) = 5272.9; total 77364.55 mm³. Match to 0.1 mm³: the engine built what the source says.

## Result
- Live row (cadai, 2026-12-18-1554): turns 1, input 158201 tokens, output 1474, wall 48.6 s. Flags: valid true, volume false, bbox true, orientation true. Per-file `error`: null for all six files.
  - Volumes cm³: Shell 81.08 (ref 79.6, +1.9 %), Skel 74.45 (ref 67.3, +10.6 %), Full 333.89 (ref 332, +0.6 %). A and B equal.
  - pz 75.300, face angle 39.489°, normal (±0.5789, −0.2632, 0.7717).
- build123d row: turns 1, input 249124, output 1865, wall 83.1 s. Same flags (volume false only by Skel 61.95). Per-file `error`: null.
- Classification:
  - Skeleton volume (both backends): ambiguous prompt, not an engine defect and not a missing feature. The prompt does not place the 4 posts; the engine output matches the analytic volume of the agent's source exactly.
  - No other failure. Shell and Full pass in both backends; cadai used fewer tokens (−37 %) and less wall time (−41 %) than build123d.
- New tasks: none. No cadai defect or missing feature was found. `prompt.md` and `reference.json` are unchanged (rule 3).
- Known limit: the skeleton check stays red for any agent that does not guess the owner's post layout. Only the owner can fix it (prompt detail or reference), not an iteration.
