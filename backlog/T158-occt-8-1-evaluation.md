---
id: T158
title: Evaluate OCCT 8.1 once it is tagged
status: blocked
priority: 4
depends: [T146]
---

## Goal
FreeCAD marks fillet bugs #31868 and #32309 "fixed in OCC 8.1.0". T146 found no 8.1 tag
(newest `V8_0_2`, 2026-12-20) and kept 7.9.3: 8.0.2 fixes no blocked case and breaks the
T096 sliver fillet. Blocked until `git ls-remote --tags https://github.com/Open-Cascade-SAS/OCCT`
lists a `V8_1_0` (or newer) release tag; then this task is `ready`.

## Acceptance criteria
- Pin 8.1.x in `scripts/build-occt.sh` (tag + sha256, provenance written), add
  `third_party/occt/<version>/patches/` with the marker patch, add it to `KNOWN_VERSIONS`
  in `crates/cad-kernel/tests/occt_build.rs`.
- Run the gate and the golden evals with `CADAI_OCCT=local CADAI_OCCT_VERSION=<version>`;
  fix shim breaks behind `OCC_VERSION_HEX`.
- Run the six T125 programs (T146 Research) and the three T096 sliver tests that fail on
  8.0.2; write the result per case.
- Decision in Research with numbers: switch the default or stay on 7.9.3.

## Research
(empty)

## Result
(empty)
