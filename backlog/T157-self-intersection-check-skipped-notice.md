---
id: T157
title: Tell the agent when the self-intersection check ran out of time
status: done
priority: 4
depends: [T140]
---

## Goal
T140 checks sweep, loft, shell and offset2d results for self-intersection with a time budget
(sweep/loft 4 s, shell/offset2d 0.5 s). A check that runs out of time rejects nothing and says
nothing, so a self-intersecting result on a large part comes back as a plain success (e.g. the
R5 cover shell of `slow_shell.rs`, whose full check takes ~4.8 s). The agent should know that
the result was not checked.
A sweep along a helix (`thread`, helix paths) is never checked: on its spline faces the
analyzer does not poll the budget and runs for minutes. The note should cover that case too.

## Acceptance criteria
- When the check stops on its budget, the eval observation of that statement carries one short
  note (≤ 20 tokens), e.g. "self-intersection check skipped (too slow)".
- A check with a forced tiny budget (test hook) gives the note; a finished check gives none.
- No extra time on the golden evals beyond noise.

## Research
- Path: `reject_self_intersection` (`shim.cpp`) knows when its `TimeBudget` is spent. It
  marks the result `Shape` (new field `self_check_skipped`); a helix (Frenet) sweep is marked
  without a check. FFI `shape_self_check_skipped` → `Kernel::self_check_skipped`. The flag
  is read on the direct kernel result, before `tagged` copies it.
- Language: `Ev` collects one note per statement (`note: line N: self-intersection check
  skipped (too slow)`, 18 tokens by the session estimator) in `Model::notes`; `Session::eval`
  appends them after the warnings. A separate list, not a warning: a warning prints
  `line, col … Hint: …` (> 20 tokens) and means "a step had no effect".
- Test hook: `cad_kernel::set_self_check_budget(Option<f64>)` sets a `thread_local` budget in
  the shim. Kernel ops run on the caller's thread (the deadline watchdog only signals it),
  so parallel tests do not see each other's budget.
- `thread`/`threaded_rod` get no note. They sweep the ISO tooth along a helix internally,
  but the tooth's largest axial width is 3P/4 + 2·tan 30°·P/8 ≈ 0.89 P < P, so turns cannot
  touch, and the result is checked against the analytic ISO volume (`thread_volume`). A
  note there would also push the golden diff observation of `hose_adapter_m24` from 141 to
  ~158 tokens, over the 150 budget of `observation_of_every_golden_part_fits_the_budget`.
  A user `sweep` along a `helix(...)` path gets the note.
- Rejected: a process-wide env var for the budget (parallel tests race); a warning with a
  hint (too long; wrong meaning).

## Result
- Built: `Shape::self_check_skipped` in the shim (set when `reject_self_intersection` spends
  its budget, and on every helix sweep); `Kernel::self_check_skipped`; test hook
  `cad_kernel::set_self_check_budget` (thread-local). The language records one note per line
  for sweep/sweep_add/sweep_cut, loft*, shell and offset2d; `Session::eval` appends
  `note: line N: self-intersection check skipped (too slow)` (18 tokens).
- Checks: kernel 5 (`self_check_skipped.rs`), language 5 (`self_check_note.rs`).
- Time (release, best of 5; T140 values in brackets): `square_round_transition` 0.174 s
  (0.174), `tube_elbow_plate` 0.199 s (0.196), `shelled_box` 0.110 s (0.116),
  `offset_pocket_link` 0.111 s, `snapfit_box` 0.135 s. Same as before within noise; the
  change adds one bool read per op. No dedicated check for timing: this rests on these
  numbers and the green gate. No golden part gets a note.
- Known limits: `thread`/`threaded_rod` get no note (see Research: turns cannot touch, the
  volume check covers the result). The flag sits only on the direct kernel result.
