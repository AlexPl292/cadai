---
id: T025
title: cad CLI and stdio MCP server
status: done
priority: 8
depends: [T008, T023, T024]
---

## Goal
Thin surfaces over the session: a `cad` CLI for scripts and a stdio MCP server for agents.

## Acceptance criteria
- `cad eval <file>` prints the observation; exit code ≠ 0 and the error with line/col on failure.
- `cad inspect <file>` prints faces/edges with tags; `cad export <file> <out>` (format from the
  extension); `cad spec` prints the language reference.
- MCP stdio server with ≤ 5 tools (eval, undo/checkpoint, inspect, export/preview, spec);
  an integration test drives it over JSON-RPC: initialize, tools/list, eval, failing eval
  (state kept), undo.

## Research
- Crate `cad-cli`: library `cad_cli` (commands, MCP handler) + binary `cad`. `cad mcp` runs the
  stdio server, so one binary serves both surfaces (vision: "cad-cli / cad-mcp").
- MCP transport: stdio, one JSON-RPC 2.0 message per line (MCP spec "stdio" transport).
  Hand-written with `serde_json`; rejected `rmcp` (async runtime + macros for 5 tools, more
  dependency weight than the protocol itself). Methods: `initialize` (echo a supported
  `protocolVersion`, else latest `2025-06-18`), `notifications/*` (no reply), `ping`,
  `tools/list`, `tools/call`. Unknown method → `-32601`; unknown tool / bad arguments →
  `-32602`; bad JSON → `-32700` with `id: null`; the server keeps running. EOF → exit 0.
- Tool errors (language errors, nothing to undo, ...) are `result.isError = true` with the text,
  as the MCP spec asks, so the agent sees them.
- 5 tools: `eval {source}`, `history {action: undo|checkpoint|restore, name?}`,
  `inspect {part?}`, `export {path?, view?}`, `spec`. Progressive disclosure: tool descriptions
  are short and point to `spec`; the grammar is sent only on request.
  `export` without `path` returns the PNG preview inline (`image` content, base64) so the
  agent can look at it; with `path` the format comes from the extension (step/stp, stl, glb, png).
- PNG: single iso view, 512 px cell; `view=front|top|right|iso|sheet` (`sheet` = four-view).
  Mesh tolerance: 1e-3 × bbox diagonal (relative, so small and large parts both mesh well).
- `inspect` text: one line per face/edge: `f3 plane tags=plate area=771.726 center=(...) normal=(0, 0, 1)`.
  Numbers use the observation formatter (6 significant digits); `cad_core::observe::num` becomes public.
- CLI errors: `cad: <file>: line L, col C: message Hint: ...` on stderr, exit 1; usage errors exit 2.
- Edge cases: missing file, unknown extension (no file written), export of a failing model,
  undo with nothing committed, failing eval keeps the session state, malformed JSON line.

## Result
The cad binary supports eval, inspect, export, spec and mcp. The stdio server
offers five tools with session history and inline PNG previews. State lasts
for one server process. All 14 CLI and 11 MCP integration checks passed.
