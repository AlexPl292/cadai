---
id: T023
title: Export - STEP, STL, GLB
status: done
priority: 8
depends: [T008]
---

## Goal
Real CAD output: the result part as STEP for CAD tools, STL/GLB for meshes and viewers.

## Acceptance criteria
- STEP export; re-import of the file gives the same volume, area, bbox and face/edge counts
  (round-trip test, relative tolerance 1e-6).
- STL export (binary); triangle count > 0, mesh bbox equals the part bbox within the mesh
  tolerance, mesh volume within 1 % of the part volume.
- GLB export: valid glTF 2.0 binary header, one mesh, same bbox check as STL.
- Export of a path in a missing directory is a clear error.

## Research
Chosen approach:
- Kernel trait gets `export_step`, `import_step` (round trip, and later STEP input) and
  `mesh(shape, tolerance) -> Mesh` (positions + triangles, outward winding). OCCT:
  `STEPControl_Writer`/`STEPControl_Reader` (TKDESTEP, TKXSBase), `BRepMesh_IncrementalMesh`
  (TKMesh) on a `BRepBuilderAPI_Copy` so meshing never mutates a shared shape.
- STL (binary) and GLB are written in Rust from `Mesh` (`cad_kernel::export`). Reason: the
  same `Mesh` feeds the PNG preview (T024); GLB via `RWGltf_CafWriter` would need an XCAF
  document and 5+ more libraries for a 1-mesh file.
- GLB: one mesh, one primitive (POSITION + indices, no normals: glTF clients compute flat
  normals). Positions stay in model mm, Z up; the node `matrix` scales by 0.001 and turns
  Z-up to glTF Y-up, so viewers show the part in metres, upright.
- Missing parent directory: checked in Rust before any write, error names the directory and
  says to create it.
- `import_step`: a compound with exactly one solid unwraps to the solid; the result is
  validated; tags are not stored in STEP, so imported faces have none.
Rejected:
- `StlAPI_Writer`: fine for STL, but would give a second triangulation path next to `mesh`.
- Asserting round-trip equality only against cadai's own metrics: the checks also compare
  with analytic values (constitution rule 2).
Edge cases: path not UTF-8, empty parent (current dir), reversed faces (flip winding),
face without triangulation (error), mesh tolerance <= 0 or non-finite (error).

## Result
- Built: `Kernel::export_step`, `import_step`, `mesh` (+ `Mesh`); `cad_kernel::export::{write_stl,
  write_glb}`. New OCCT libs: TKMesh, TKXSBase, TKDE, TKDESTEP.
- Checks: 9 in the test commit + 2 review checks (seen red first). Provenance analytic and
  oracle build123d (topology counts, `solid_plus_face.step` fixture).
- Numbers: STEP round trip matches analytic volume/area/bbox within 1e-6; STL/GLB mesh bbox
  within the 0.01 mm deflection; STL mesh volume within 1 %.
- Known limits: GLB has no normals (clients compute flat normals); no surface (language,
  session, CLI) calls export yet — T025 wires it; test outputs go to the temp dir and are not
  deleted; OCCT message printers are cleared process-wide on the first STEP call.
