---
id: T161
title: 3MF export (slicer input)
status: in-progress
priority: 3
depends: []
touches: [cad-kernel, cad-cli, oracle]
---

## Goal
The owner wants parts to go straight to a 3D printer. cadai exports STEP and STL only. Add 3MF
(the slicers' native input, keeps units and several bodies). Slicing through a slicer CLI is
T163, which reads this 3MF.

## Acceptance criteria
- `cad export part.cad part.3mf` (and the MCP `export` tool with a `.3mf` path): valid 3MF
  package (zip, OPC content types and relationship, 3D model XML, millimetres, one object per
  solid, each object a closed mesh).
- Checks: the file opens with a reference reader (oracle: `lib3mf` from `uv`), volume and bbox
  equal the solid's within the mesh tolerance, several solids give several objects.
- Negative: a missing output directory or an empty mesh list is a clear error, no file.

## Research
- Owner's machine (2026-12-20): OrcaSlicer 2.5.4 installed by Homebrew cask (for T163).
- Split (rule 7): the old goal was 3MF export plus `cad slice`. This task keeps the export;
  `cad slice` is T163 (`depends: [T161]`).
- The language has no `export(...)` function; exports go through `cad export` and the MCP
  `export` tool (`cad_cli::export_to`, format from the extension). 3MF joins there.
- One object per solid: `Mesh` has no solid ids and other tests build `Mesh` literals, so a new
  kernel call `mesh_solids(shape, tol) -> Vec<Mesh>` meshes one copy and walks its solids
  (`TopAbs_SOLID`); a shape without a solid gives one mesh of all its faces.
- Closed mesh: `mesh` keeps each face's own nodes, so edges are not shared. BRepMesh places the
  nodes of a shared edge at the same 3D points for both faces; the 3MF writer welds equal
  coordinates (exact bits) per object. 3MF core spec 1.3 §4.1: a `model` object mesh must be
  manifold and oriented (every edge in exactly two triangles, opposite directions).
- Package: OPC zip with `[Content_Types].xml`, `_rels/.rels` (type
  `http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel`, target `/3D/3dmodel.model`),
  `3D/3dmodel.model` (`unit="millimeter"`, core namespace
  `http://schemas.microsoft.com/3dmanufacturing/core/2015/02`). Deflate through `flate2`
  (already in `Cargo.lock` through `png`); the zip container (local headers, central directory,
  CRC-32 through `crc32fast`) is written by hand: about 60 lines, no new crate tree.
- Reference reader: `lib3mf` 2.5.0 (3MF Consortium's reference implementation, pip wheel) in the
  oracle (`oracle/read_3mf.py` prints JSON: unit, objects, volume, bbox, manifold). The CLI test
  runs it through `uv` when `uv` is on PATH (the owner's gate); without `uv` it says so and
  checks the file with its own spec reader only.
- Mesh tolerance: as STL, 1e-3 of the bbox diagonal. Volume bound: the mesh is within the
  deflection `d` of the surface, so |V_mesh − V| ≤ A·d (A = surface area).
- Rejected: the `zip` crate (large dependency tree, offline lock); STL-style mesh without
  welding (not manifold, slicers repair or reject it).

## Result
(empty)
