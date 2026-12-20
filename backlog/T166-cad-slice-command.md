---
id: T166
title: `cad slice` to G-code through a slicer CLI
status: in-progress
priority: 3
depends: [T161]
touches: [cad-cli]
---

## Goal
The owner wants parts to go straight to a 3D printer. Competitors (text-to-cad) slice through
OrcaSlicer's CLI. cadai writes 3MF (the slicers' native input). Add a `cad slice` command that
runs an installed slicer CLI on that 3MF and reports what an agent needs: print time,
filament, layers, warnings.

## Acceptance criteria
- `cad slice part.cad --printer <profile> [--filament ..] [--process ..] -o out.gcode.3mf`:
  finds the OrcaSlicer CLI (env `CADAI_SLICER` overrides), passes
  only profiles the user gives or the slicer's own system presets, never invents settings.
  Output observation: estimated time, filament grams/metres, layer count, slicer warnings.
  (PrusaSlicer and Bambu Studio: split to T167.)
- No slicer installed: a clear error that names the supported slicers and how to install
  them. The slicer runs as an external process with a timeout (T138 style), never in-process.
- Checks: argument building and output parsing with recorded slicer output fixtures; one live
  slice of a 20 mm cube when a slicer is present (gate run on the owner's machine), its
  filament volume close to the cube volume × infill model documented in the test.
- Sending to a printer is out of scope: the user starts the print.

## Research
- Owner's machine (2026-12-20): OrcaSlicer 2.5.4 installed by Homebrew cask; CLI binary
  `/Applications/OrcaSlicer.app/Contents/MacOS/OrcaSlicer` (`--help` works headless). Look
  there when `CADAI_SLICER` is unset and nothing is on PATH.
- Split from T161 (T161 does the 3MF export). The slicer reads the 3MF that `cad export`
  writes (`cad_cli::export_to` with a `.3mf` path).
- Split (rule 7, split 1 of this goal): PrusaSlicer and Bambu Studio go to T167. Neither is
  installed here, their CLIs differ (PrusaSlicer: `--export-gcode`, `.ini`/profile names;
  Bambu Studio: plain JSON profiles), and no live check could prove them.
- Probes with OrcaSlicer 2.5.4 (20 mm cube from `cad export cube.cad cube.3mf`):
  - System presets ship packed (`Contents/Resources/profiles/<Vendor>.opc`). A preset name
    on `--load-settings` fails ("can not find setting file"). A user JSON with `inherits`
    fails ("Preset was not found in the loaded bundle"). What works: a JSON
    `{"type":"machine","name":"<exact system name>","from":"system","inherits":""}` and a
    `--datadir` whose `system/` holds the `.opc` bundles (symlinks work). Without that
    datadir (GUI never run) it fails: "directory_iterator ... system".
  - Unknown preset name: not an error by itself; the slicer keeps built-in defaults and
    then fails with exit 205 ("Relative extruder addressing requires ... G92 E0"). cadai
    adds a hint to check the preset names.
  - No `--process` / no filament: the slicer slices with built-in defaults
    (`print_settings_id` empty). cadai passes nothing and says so in the report.
  - `--outputdir` must be absolute, else `--export-3mf` fails ("Project export ... failed").
    `--export-3mf` takes a file name inside the output dir.
  - `--export-statistics` writes `plate_1.statistics.json`: `summary.time` (s),
    `layer_count`, `filaments[].length` (mm), `volume` (mm³), `weight` (g). Used for the
    report (no G-code parsing).
  - Stdout is empty on success. Warnings go only to the log: `--debug 2 --logfile <f>`
    gives `got warnings: <text>` (continued on following lines) and `plate 1: found
    NON_CRITICAL slicing warnings: <text>` (a T-shaped part with an overhang). Errors:
    `got error when validate: <text>`.
  - Cube, X1C 0.4 + `0.20mm Standard @BBL X1C` + `Bambu PLA Basic @BBL X1C`: 1752.6 s,
    100 layers, 1321.37 mm, 3178.3 mm³, 3.957 g; 2.7 s wall time with all bundles linked.
- Approach: `cad slice` evaluates the part, writes the 3MF into a temp work dir, writes
  one preset JSON per preset name (an existing file path is passed as given), links the
  bundles into `work/data/system`, runs the slicer as a child process with the command's
  `--timeout` window (kill on expiry), moves `out.gcode.3mf` (or `plate_1.gcode` for a
  `.gcode` output) to `-o`, and prints one report line plus one line per warning.
- Rejected: parsing G-code comments (slicer-specific text; the JSON has all numbers);
  passing settings overrides (the criteria forbid invented settings); using the owner's GUI
  datadir (absent until the GUI runs once, and it may hold user edits).
- Edge cases: `CADAI_SLICER` names a missing file; no slicer anywhere; slicer hangs; slicer
  exit ≠ 0 (report its log and output); missing statistics file; profile path that ends in
  `.json` but does not exist; output extension other than `.gcode.3mf` / `.gcode`.

## Result
(empty)
