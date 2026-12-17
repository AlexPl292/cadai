---
id: T029
title: Resolve benchmark solid references
status: done
priority: 9
depends: [T026]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Load inline and relative oracle references for every single solid into T026 measurements. Report file and field for malformed data.

## Research
T009 has two inline primitives and twelve one-hop links relative to reference.json. Parse shared fields directly because Expected also requires area and topology. Keep T012 separate. Split live runs into T032 to verify scoring inputs before spending 30 sessions.

## Result
cad_evals::load_reference resolves all 14 trusted single-solid references and reports malformed measurement fields. Live sessions and reporting remain in T032.
