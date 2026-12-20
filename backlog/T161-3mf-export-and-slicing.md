---
id: T161
title: 3MF export and `cad slice` to G-code through a slicer CLI
status: ready
priority: 3
depends: []
touches: [cad-kernel, cad-cli]
---

## Goal
The owner wants parts to go straight to a 3D printer. Competitors (text-to-cad) slice through
OrcaSlicer's CLI. cadai exports STEP and STL only. Add 3MF (the slicers' native input, keeps
units and several bodies) and a `cad slice` command that runs an installed slicer CLI and
reports what an agent needs: print time, filament, layers, warnings.

## Acceptance criteria
- `export("part.3mf")` (and CLI `--format 3mf`): valid 3MF package (zip, 3D model XML,
  millimetres, one object per solid). Checks: the file opens with a reference reader
  (oracle: `trimesh` or `lib3mf` from `uv`), volume and bbox equal the solid's within the
  mesh tolerance, several solids give several objects.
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

## Result
(empty)
