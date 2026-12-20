---
id: T167
title: `cad slice` with PrusaSlicer and Bambu Studio
status: ready
priority: 5
depends: [T166]
touches: [cad-cli]
---

## Goal
`cad slice part.cad --printer <profile> -o out` runs an installed slicer CLI on the part's 3MF
and reports print time, filament, layers and warnings. It supports OrcaSlicer only. Owners
with PrusaSlicer or Bambu Studio cannot slice. Add both as slicer backends.

## Acceptance criteria
- Slicer search (no `CADAI_SLICER`): OrcaSlicer, then Bambu Studio, then PrusaSlicer, on
  PATH and in the standard install places (macOS `.app` bundles). `CADAI_SLICER` may name
  any of the three; the kind comes from the binary name or `--help` output.
- PrusaSlicer: G-code output (`.gcode` or `.bgcode`), system presets by name
  (`--printer-profile`/`--print-profile`/`--material-profile` or the equivalent of the
  installed version), profile files passed as given. Report from the G-code header comments
  (estimated time, filament mm/cm³/g, layer count) and warnings from the slicer output.
- Bambu Studio: same arguments and statistics as OrcaSlicer where its CLI matches; its system
  presets are plain JSON files in `Resources/profiles/BBL`.
- The no-slicer error names all three slicers with install hints.
- Checks: argument building and output parsing with recorded output fixtures of each slicer
  (record them on a machine that has the slicer); a live slice of a 20 mm cube per installed
  slicer, filament volume within the infill model of the OrcaSlicer live check.

## Research
(empty)

## Result
(empty)
