---
id: T008
title: Agent surface - transactions, observation diff, export, preview, CLI, MCP
status: ready
priority: 8
depends: [T006, T017, T018, T019, T020]
---

## Goal
Make the engine usable by an agent end to end.

## Acceptance criteria
- Transactions: eval is atomic; failure rolls back; checkpoint/undo.
- Observation: text diff ≤ ~150 tokens per part (validity, volume, bbox, feature summary).
- Export: STEP (round-trip test: re-import gives the same metrics), STL, GLB.
- PNG preview (OCCT tessellation + software raster or OCCT offscreen); 4-view option.
- `cad` CLI (`eval`, `inspect`, `export`, `spec`) and a stdio MCP server with ≤ 5 tools.
- May be split into several tasks in phase 2.

## Research

## Result
