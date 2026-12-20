---
id: T157
title: Tell the agent when the self-intersection check ran out of time
status: ready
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
(empty)

## Result
(empty)
