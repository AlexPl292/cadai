# OrcaSlicer output fixtures (T166)

Recorded 2026-12-20 with OrcaSlicer 2.5.4 (macOS, Homebrew cask), files copied unchanged.
Input: the 3MF of `cad export` for each part. Presets (system, resolved through a
`--datadir` whose `system/` links the app's `.opc` bundles): printer
`Bambu Lab X1 Carbon 0.4 nozzle`, process `0.20mm Standard @BBL X1C`, filament
`Bambu PLA Basic @BBL X1C`. Common arguments:
`--debug 2 --logfile <log> --slice 0 --export-statistics --outputdir <abs dir>`.

- `cube.statistics.json`, `cube.log`: `result = box(20, 20, 20)`; exit 0.
- `tee.log`: `post = box(4, 4, 20)`, `top = box(30, 30, 3).translate([-13, -13, 20])`,
  `result = post + top` (an overhang without support); exit 0.
- `bad.log`, `bad.stdout`: the cube with printer preset name `No Such Printer 0.4 nozzle`
  (not a system preset) and the process above, no filament; exit 205.
