---
id: T008
title: Session - atomic eval, undo/checkpoints, observation diff
status: done
priority: 8
depends: [T006, T017, T018, T019, T020]
---

## Goal
Make the engine usable by an agent in a loop: every eval is a transaction, a failed eval
leaves the last good model, the agent can step back, and each eval returns a compact text
observation of what changed. First part of the agent surface; export (T023), preview (T024)
and CLI/MCP (T025) build on it.

## Acceptance criteria
- `Session::eval(src)`: on success the session holds the new source and model and returns an
  observation; on any error (parse, evaluation, kernel) it returns the error and the session
  keeps the previous source and model unchanged.
- `Session::undo()` returns to the previous committed state; undo with nothing to undo is a
  clear error, not a panic.
- `Session::checkpoint(name)` / `Session::restore(name)`: restore returns to the named state;
  an unknown name is an error that lists the known names. A restore can be undone.
- Observation of the result part contains: validity, solid count, volume, area, bbox, face and
  edge counts with face types, and a feature summary (statement name → number of faces it
  tagged). Numbers have ≥ 6 significant digits so volumes can be checked against references.
- Observation after a change shows the previous value next to each changed number, the added and
  removed features, and says `no change` when nothing changed.
- Observation size ≤ 150 tokens (conservative estimate, see test) for every golden eval part and
  for a part with 30 features.

## Research
- Split: the original T008 (transactions, observation, export, preview, CLI, MCP) is several
  iterations. T008 = session + observation; T023 export, T024 preview, T025 CLI + MCP.
  T009, T012, T014 now also depend on T025.
- Placement: `Snapshot` and the observation text live in `cad-core` (`observe.rs`), built from
  kernel `Metrics` and face tags, so they do not depend on the language. `Session` lives in
  `cad-lang` (`session.rs`): it evaluates source text, and `cad-core` cannot depend on
  `cad-lang`.
- Atomicity: `cad_lang::eval` is pure (it returns a new `Model` or an error); the session
  commits only on `Ok`. Rollback = do not commit. No kernel-level undo needed.
- History: a stack of committed states (`Rc<State>` = source + model + snapshot). `undo` pops
  (needs ≥ 2 states); `checkpoint` stores the current state by name (overwrites); `restore`
  pushes the stored state, so `undo` reverts a restore.
- Feature summary: for each statement name in program order, the number of result faces whose
  tags contain it; names with 0 faces are left out. At most 8 shown, then `+N more`.
- Numbers: 6 significant digits, trailing zeros trimmed. Bbox coordinates are rounded to the
  same absolute resolution (6 digits of the largest extent), so OCCT tolerance noise (1e-7)
  prints as 0. "Changed" = the formatted strings differ, so noise is not reported as change.
- Diff: changed number → `new (was old)`; feature changes → `added: a, b; removed: c`;
  nothing changed → `no change`.
- Token budget: no tokenizer in the repo. The test uses a conservative estimate: every
  punctuation char = 1 token, a letter run = ceil(len/4), a digit run = ceil(len/3)
  (BPE tokenizers split digits in groups ≤ 3).
- Rejected: kernel-level transactions (OCCT shapes are immutable values, so nothing to roll
  back); a JSON observation (more tokens than text, the vision asks for a text diff).
- Edge cases: undo on a fresh session; checkpoint on an empty session; restore unknown name;
  failed eval after an undo keeps the undone state; same source twice gives `no change`.

## Result
- Built: `cad_core::observe` (`Snapshot`, `observe`) and `cad_lang::Session` (`eval`, `undo`,
  `checkpoint`, `restore`, `source`, `model`, `snapshot`, `SessionError`).
- Checks: 15 in the test commit + 2 review checks (`crates/cad-lang/tests/session.rs`), all
  seen red first. Provenance analytic.
- Gate green, evals 12/12.
- Observation format: header, volume/area, bbox, faces (types), edges, features (≤ 8 shown),
  added/removed (≤ 5 each). Changed numbers, type counts and feature counts show `(was …)`.
- Known limits: the largest golden diff (hole_plate after a seed box, everything changed) is
  close to the 150-token estimate; more change detail must replace, not add, text. Feature
  counts beyond the first 8 features are not shown. Measuring errors (rare) point at the
  result statement.
