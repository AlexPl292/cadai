---
id: T025
title: cad CLI and stdio MCP server
status: ready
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

## Result
