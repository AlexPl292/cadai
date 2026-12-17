---
id: T039
title: Publish paired ModelMania results
status: done
priority: 9
depends: [T036]
---

## Acceptance criteria
Write both T036 summaries keyed by cadai and build123d to modelmania-<date>.json under a supplied results directory. Reject incomplete pairs before writing and preserve existing runs with a path diagnostic.

## Research
Score both normalized session maps against one manifest before creating the file. Use exclusive creation because truncation loses earlier measurements. Split live work into T042 since T030 only sets a working directory and read isolation needs independent verification.

## Result
publish writes both summaries to one dated JSON file. One synthetic integration check covers incomplete input, distinct scores and collision handling. The caller supplies the date. Live runs remain in T042.
