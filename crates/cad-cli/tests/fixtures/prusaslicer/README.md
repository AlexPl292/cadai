# PrusaSlicer output fixtures (T169)

Recorded 2026-12-20 with PrusaSlicer 2.9.8 (macOS, Homebrew cask), files copied unchanged.
Input: the STL of `cad export` for each part. System presets resolved through a
`--datadir` whose `vendor/` links every `*.ini` bundle of the app's `Resources/profiles` and
whose `PrusaSlicer.ini` installs every printer model of those bundles (`[vendor:<V>]`,
`model:<M> = <variants>`). Common arguments:
`--datadir <dir> --printer-profile "Original Prusa MK4 0.4 nozzle"
--print-profile "0.20mm SPEED @MK4 0.4" --material-profile "Prusament PLA @PG"
--export-gcode -o <file>`.

- `cube.gcode`: `result = box(20, 20, 20)` with `--no-binary-gcode`; exit 0.
- `cube.bgcode`: the same with `--binary-gcode`; exit 0.
- `tee.stdout`: stdout and stderr of `post = box(4, 4, 20)`,
  `top = box(30, 30, 3).translate([-13, -13, 20])`, `result = post + top` (an overhang
  without support), `--no-binary-gcode`; exit 0.
- `bad.stdout`: stdout and stderr of the cube with printer preset name
  `No Such Printer 0.4 nozzle`; exit 1.
