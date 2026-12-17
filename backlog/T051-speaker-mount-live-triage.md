---
id: T051
title: Speaker wall mount - triage of the first live run
status: blocked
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

## Result
