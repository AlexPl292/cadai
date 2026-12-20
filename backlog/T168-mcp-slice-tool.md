---
id: T168
title: `slice` tool in the MCP server
status: ready
priority: 6
depends: [T166]
touches: [cad-cli]
---

## Goal
The CLI command `cad slice <file.cad> --printer P [--process Q] [--filament F]... -o <out>`
runs OrcaSlicer on the part and reports print time, filament, layers and warnings. Agents
that use cadai over MCP have no such tool. They must leave MCP to slice a part.

## Acceptance criteria
- The MCP tool `slice` takes `printer` (string, required), `process` (string), `filaments`
  (list of strings), `output` (path, `.gcode.3mf` or `.gcode`) and the optional `timeout`.
  It slices the session's current result part.
- Its text result equals the CLI report for the same part and presets. Checks use a fake
  slicer (`CADAI_SLICER`) that writes recorded OrcaSlicer output.
- Errors (no slicer, bad output name, slicer failure, timeout) are tool errors with the same
  text as the CLI. They are not RPC failures.
- The tool list and its description stay within the token budget checks of the MCP server.

## Research
(empty)

## Result
(empty)
