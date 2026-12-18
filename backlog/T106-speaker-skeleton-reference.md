---
id: T106
title: Speaker wall mount - oracle reference volume for the specified skeleton
status: ready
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
(empty)

## Result
(empty)
