---
id: T146
title: Evaluate OCCT 8.0.x (and 8.1) through the local build
status: in-progress
priority: 3
depends: [T133]
---

## Goal
FreeCAD marks fillet bugs #31868 and #32309 "fixed in OCC 8.1.0"; the OCCT 8.0.1 notes list a
chamfer crash fix and a boolean-section hang fix (`docs/research-complaints.md`, opportunity 8).
cadai uses 7.9.3 (Homebrew). With the local build (T133), measure whether 8.0.x fixes cadai's
blocked kernel cases and breaks nothing.

## Acceptance criteria
- Build OCCT 8.0.x with the T133 script (version as a parameter); run the gate and all golden
  evals against it; list API changes that broke the shim and fix them behind a version switch.
- Run the checks of blocked kernel tasks (T125 and any other blocked fillet/draft task) against
  8.0.x; write the result per task in Research.
- Decision in Research: switch the default to 8.0.x or stay on 7.9.3, with numbers. The oracle
  (build123d's OCP) version difference is written down (see the next-task note on oracle OCCT).
- If 8.1 is released by then, evaluate it the same way.

## Research
(empty)

## Result
(empty)
