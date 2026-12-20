---
id: T143
title: STEP export round-trip check
status: in-progress
priority: 4
depends: []
---

## Goal
Exported STEP files sometimes lose faces or change volume when re-read (build123d #1529, #693;
CadQuery #1678; `docs/research-complaints.md`, opportunity 7). An agent that exports never
learns about it. cadai re-reads its own STEP and compares.

## Acceptance criteria
- After `export ... .step`, re-read the file, check validity, solid count, volume and bbox
  against the exported shape (tolerances written in the test with a reason). A mismatch is an
  error naming what differs; an option skips the check for very large parts.
- Checks: round-trip of every golden part passes; a forced mismatch (fixture with a broken
  STEP) is reported.

## Research
(empty)

## Result
(empty)
