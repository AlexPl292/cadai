---
id: T143
title: STEP export round-trip check
status: done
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
- Approach: `cad_kernel::step_check::step_roundtrip(kernel, shape, path)`, generic over
  `Kernel`: `import_step` (already validates; an invalid or unreadable file is an error),
  then `metrics` of both shapes; compare validity, solid count, volume, bbox. Called by
  `cad_cli::export_to` after a STEP write; the CLI and MCP report the result in the `wrote`
  line. Skip: `--no-step-check` (CLI), `step_check: false` (MCP).
- Measured drift of an intact round trip on the 31 golden parts (probe with tolerances
  1e-13): volume at most 1.1e-7 relative (`m6_bolt`, helical spline faces; `hose_adapter_m24`
  3.4e-9), others < 1e-12; bbox < 1e-7 of the side. Tolerances (set in the test
  commit): volume 1e-6 relative (9× margin), bbox 1e-6 of the largest side. A 0.01 mm change of a 30 mm box (3.3e-4) is caught.
- Rejected: face/edge count comparison (not in the criteria; a lost face already shows as a
  solid-count, validity or volume change); deleting the file on a
  mismatch (the agent may still want it; the error says the file was written).
- Fixture `tests/data/box_missing_face.step`: a box export with one face removed from the
  `CLOSED_SHELL` by hand.

## Result
- `cad_kernel::step_check::step_roundtrip`: re-reads a STEP file, compares validity, solid
  count, volume (1e-6 relative) and bbox (1e-6 of the largest side); an error names each
  metric with both values, the file, and a hint.
- `cad export x.step` and MCP `export` run it after every STEP write and report it in the
  `wrote` line; `--no-step-check` / `step_check: false` skip it.
- All 31 golden parts round-trip (`evals/tests/step_roundtrip.rs`, ~13 s debug).
- Known limits: the check re-reads with cadai's own OCCT; a file that OCCT reads fine can
  still fail in another CAD reader. Volume margin on helical threads is 9× (1.1e-7 vs 1e-6).
