# Bambu Studio output fixtures (T169)

Recorded 2026-12-20 with Bambu Studio 02.09.02.65 (macOS, Homebrew cask), files copied
unchanged. Input: the 3MF of `cad export` for each part. Presets: printer
`Bambu Lab X1 Carbon 0.4 nozzle`, process `0.20mm Standard @BBL X1C`, filament
`Bambu PLA Basic @BBL X1C`, each the app's system preset JSON
(`Resources/profiles/BBL/...`) merged with its `inherits` chain, `inherits` set to `""`.
Common arguments: `--debug 2 --load-settings "<printer>;<process>" --load-filaments
<filament> --slice 0 --outputdir <abs dir>`.

- `cube.gcode` (`plate_1.gcode` of the output dir), `cube.stdout`:
  `result = box(20, 20, 20)` with `--export-3mf out.gcode.3mf`; exit 0.
- `tee.stdout`: `post = box(4, 4, 20)`, `top = box(30, 30, 3).translate([-13, -13, 20])`,
  `result = post + top` (an overhang without support); exit 0.
- `bad.stdout`: the cube with the process changed to `layer_height` 0.9 (more than the
  0.4 nozzle); exit 205.
