---
id: T012
title: Real-world acceptance - speaker wall mount
status: done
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

Scope of this iteration (rule 9): the live session runs in `scripts/bench.sh`; this task builds the host scoring and the agent instructions. Turns/tokens come from the first live run; that run's failures become backlog tasks (bench-results triage in Plan).

Chosen approach:
- Checker in Rust, `evals/src/speaker_mount.rs` (std + serde_json only, no cad-kernel/cad-lang), CLI `check_speaker_mount <reference.json> <dir>`, wrapper `bench/check_speaker_mount.sh`. `bench_run` calls the same function for the `speaker-wall-mount` task.
- The agent gets the six output names from `reference.json` `outputs` through `BENCH_OUTPUTS`; `bench-agent.sh` asks for these STL files (plus `model.<ext>` as the source).
- STL: binary (size = 84 + 50·n) or ASCII. Vertices welded by exact f32 value (−0 = +0); triangles with a repeated vertex dropped.
- Valid closed solid: every directed edge once and its reverse once (closed, manifold, consistent winding), one connected component, signed volume > 0 (outward normals).
- Volume: divergence theorem, Σ v0·(v1×v2)/6.
- Top face: among triangles whose normal is tilted (0.05 < nz < 0.995), the largest-area normal bucket (0.001 grid), then all triangles within 0.5° of it, then the largest-area plane offset (0.05 mm bins). normal = area-weighted mean; face angle = acos(nz).
- Peg centre: x = centre of the footprint (vertices at the minimum z), y = 0 (prompt and reference agree on y). pz = height of the top plane at the peg centre. This handles the documented inconsistency: both x=0 (prompt) and x=−40 (reference) placements pass.
- bbox: compared after shifting x by the peg centre (reference peg centre = midpoint of `bbox_A.x` = −40); B uses the same shifted box mirrored. Tolerance: 3 % of the reference span of that axis (a 3 % of a 0 coordinate would be 0). Applied to shell and full only: the prompt does not give the skeleton envelope (plate + posts).
- normal: per component |got − ref| ≤ 3 % |ref|; B expects x negated. pz, face angle, volumes: relative 3 %.
- Row: `valid`, `volume`, `bbox`, `orientation` (pz + normal + angle) and per-output details; `face_types` is null (no B-Rep in STL). The summary counts the mount as passed when these four are true.

Rejected:
- Python checker: the gate does not run Python; Rust tests run in the gate.
- Reading `model.cad`/`model.py`: the criterion forbids cadai internals; STL is backend-neutral.
- Locating the peg from the mesh: the cone/head are small and the offset is fixed by the prompt; the footprint centre is robust.

Edge cases: missing file (error names it), open mesh, two solids, inward winding, ASCII vs binary, mirrored B with A's normal, multiple top-normal planes (recess floors, peg head) — largest offset bin wins; equal areas → outermost plane.

## Result
Built:
- `evals/src/speaker_mount.rs`: STL reader (binary/ASCII), closed-solid validation, volume, bbox, footprint centre, top-plane detection, `check()` against `reference.json`. CLI `check_speaker_mount` (exit 0 pass / 1 fail / 2 usage or reference error), wrapper `bench/check_speaker_mount.sh <dir>`.
- `bench_run`: the mount job gets `BENCH_OUTPUTS` (six names from `reference.json`); `bench-agent.sh` asks for those STL files plus `model.<ext>`. The row has `valid`, `volume`, `bbox`, `orientation`, `face_types: null`, per-file `outputs`; the summary counts it with these four flags. The old "invalid or missing volume" error is gone.
- Checks: 9 checker tests (analytic wedge mesh), 1 bench integration test (fake agent writes a cube STL per prompt name). Smoke: a real `cad export` STL (filleted_plate) welds to a valid solid, 9025.6 vs 9026.2 mm³ exact.

Moved to T051 (rule 9: the live session runs only in `scripts/bench.sh`): record turns, tokens, failures of the first live run and create a task per missing feature.

Known limits:
- No self-intersection check; welding needs bit-identical shared vertices (OCCT writers do this).
- The bbox check skips the skeleton (prompt gives no envelope). Peg y is taken as 0, not located in the mesh.
- Normal and face angle are coupled (angle = acos nz); a wrong angle also fails the normal.
