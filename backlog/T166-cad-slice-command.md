---
id: T166
title: `cad slice` to G-code through a slicer CLI
status: ready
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
  finds OrcaSlicer, PrusaSlicer or Bambu Studio CLI (env `CADAI_SLICER` overrides), passes
  only profiles the user gives or the slicer's own system presets, never invents settings.
  Output observation: estimated time, filament grams/metres, layer count, slicer warnings.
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

## Result
(empty)
