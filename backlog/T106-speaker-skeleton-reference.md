---
id: T106
title: Speaker wall mount - oracle reference volume for the specified skeleton
status: done
priority: 1
depends: [T051]
---

## Goal
T051 found that the skeleton variant of the speaker wall mount was ambiguous: the prompt did not place the 4 posts, so the owner's reference volume (67.3 cm³, v3 model, unknown layout) cannot be matched. The owner delegated the layout decision (2026-12-18). `bench/tasks/speaker-wall-mount/prompt.md` now specifies the skeleton exactly (section ВЕРСИИ → Скелет): plate 3 mm under the top face, 4 vertical posts Ø16 from the wall to the top face at (0, −35), (0, 15), (−17, −10), (17, −10), screw holes through plate and posts, no hearts.

The skeleton reference volume must now come from the independent oracle (rule 2), not from cadai and not from the owner's v3 file.

## Acceptance criteria
- An oracle script (build123d, in `oracle/` or next to the task under `bench/tasks/speaker-wall-mount/`) builds the A skeleton exactly as `prompt.md` specifies (wedge plane through P with normal n, footprint with R6 corners, plate 3 mm, the 4 posts, peg, bump recesses, screw holes with countersinks) and prints its volume. The B volume equals A (mirror).
- `reference.json` → `checks.volume_cm3.skeleton` holds the oracle value; a provenance note names the script and states that the owner's v3 value 67.3 cm³ is kept as informational only (unknown post layout). Shell and full values stay unchanged.
- The oracle value is cross-checked by an analytic estimate (plate area × thickness along z + post heights, as in the T051 Research) to within 1 %.
- `bench/check_speaker_mount.sh` / `evals/src/speaker_mount.rs` read the new value; their checks stay green.
- No cadai code is used to produce the value.

## Research
- Script location: `oracle/speaker_skeleton.py`, not the task dir, so the solution does not sit next to the prompt. Run: `cd oracle && uv run measure.py speaker_skeleton.py`.
- Readings of `prompt.md` (written in the script header):
  - P = (0, 0, 75.3) (prompt), not the reference `pz` 75.29.
  - Plate = solid wedge ∩ slab between the top plane and the plane 3 below along n. Posts = vertical cylinders r 8 from z 0, cut by the top plane.
  - Peg shank goes 4 below the face, the plate is 3 thick: 1 mm of the shank sticks out under the plate (no post there). Kept, because the prompt says "колышек как у цельного клина".
  - Screw holes vertical (into the wall). "Зенковка Ø11 глубиной 12" = flat counterbore, floor 12 below the top face at the hole axis (a 45° countersink cannot be 12 deep at Ø11).
  - Recess centres P + 25u ± 32s: xy (29.55, 24.12) and (−21.65, 24.12). Both run off the footprint (x 27, y 30), so they are partial.
- Oracle: A = B = 67580.43052 mm³, valid, 1 solid, bbox z max 101.884 (owner's bbox 101.9). The owner's v3 67.3 cm³ is 0.4 % lower.
- Analytic cross-check (`evals/tests/speaker_skeleton_reference.rs`): plate A·3/nz + posts πr²(z_top − 3/nz) + peg + holes + recesses (grid over the clipped disk) = 67.5724 cm³, 0.012 % from the oracle.
- Checks: the reference test pins skeleton, shell 79.6, full 332 and a provenance note; the analytic test passes by design (it guards the constant).

## Result
- `reference.json` → `checks.volume_cm3.skeleton` = 67.5804 cm³ (oracle 67580.43052 mm³, A = B). New key `skeleton_provenance` names the script and keeps the owner's 67.3 as informational. Shell 79.6 and full 332 unchanged.
- Oracle `oracle/speaker_skeleton.py` (build123d only): valid, 1 solid, bbox z max 101.884.
- Analytic estimate 67.5724 cm³, 0.012 % from the oracle (`evals/tests/speaker_skeleton_reference.rs`).
- Checker unchanged; it reads the new value by key. Gate green, 25/25 evals; oracle pytest 16/16.
- Limits: the estimate shares the oracle's prompt readings (flat counterbore; 1 mm of peg shank under the plate). Old live results (cadai 74.45, build123d 61.95) still fail against the new value; the next live run scores against it.
