---
id: T012
title: Real-world acceptance - speaker wall mount
status: ready
priority: 10
depends: [T006, T008, T025]
---

## Goal
Prove cadai on a real, owner-provided part: `bench/tasks/speaker-wall-mount/`. This is the first end-to-end acceptance test of the whole product.

## Acceptance criteria
- A fresh agent session gets only `prompt.md` plus the cadai docs/MCP, and produces the 6 STL files with cadai.
  The session runs in the outer loop: `scripts/bench.sh` already runs the `speaker-wall-mount` job (constitution rule 9; an iteration never launches it). This task makes the host score that job: the bench prompt asks for the STL files, and `bench_run` calls the checker below for this task instead of the single-solid score. Today its row has `error` "invalid or missing volume".
- Every output is a valid closed solid.
- Metrics match `reference.json` within 3%: pz, normal, face angle, bbox of A (B mirrored), volumes of shell, skeleton, full.
- An automated checker (`bench/check_speaker_mount.*`) compares outputs with `reference.json`; it reads only `reference.json`, never cadai internals.
- Handle the documented inconsistency (peg center x=0 vs reference x=-40) as written in `reference.json`.
- Record turns, tokens, and failures in the journal. Every feature cadai lacked becomes a new backlog task before this task closes.
- `prompt.md` and `reference.json` are immutable (constitution rule 3).

## Research
Likely missing features to check first: half-space cut by an arbitrary plane, feature placement on a tilted face (local frame from a normal), countersink, fillet of selected vertical edges, shell open on one face, embossed 2D profile (heart) on side faces, mirror, STL export with resolution control.

## Result
