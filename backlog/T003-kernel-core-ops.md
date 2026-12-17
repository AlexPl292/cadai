---
id: T003
title: Kernel v0 - primitives, transforms, booleans, metrics
status: done
priority: 3
depends: [T001]
---

## Goal
The minimum kernel trait and OCCT implementation that the language layer needs first.

## Acceptance criteria
- `trait Kernel` with an OCCT implementation: box, cylinder, sphere, cone; translate, rotate; union, difference, intersection.
- Metrics: volume, area, bbox, face/edge/vertex counts, face counts by surface type, validity.
- Every operation validates its result; invalid → `Err` with a message naming the operation.
- Tests use analytic expected values (e.g. box minus through-cylinder volume) or oracle values with provenance.
- Negative tests: boolean of disjoint solids for difference keeps volume; zero-size primitive → `Err`.

## Research
Chosen approach:
- Kernel keeps OCCT placement conventions (low level; the language decides alignment later):
  box corner at origin, cylinder/cone base at z=0 on the Z axis, sphere centered at origin.
- Primitives: `BRepPrimAPI_MakeCylinder(R, H)`, `MakeSphere(R)`, `MakeCone(R1, R2, H)`.
  Headers: Standard_DomainError for R or H <= Precision::Confusion; cone raises when the half-angle is ~0 (R1 == R2).
  Rust pre-checks negative/non-finite sizes (OCCT accepts some of them silently) and R1 == R2 (hint: use a cylinder).
- Transforms: `BRepBuilderAPI_Transform` with `gp_Trsf` (translation; rotation about an axis through a point, angle in degrees).
  Zero axis → Err before OCCT (gp_Dir raises otherwise, message would be cryptic).
- Booleans: `BRepAlgoAPI_Fuse/Cut/Common` + `SimplifyResult()` (ShapeUpgrade_UnifySameDomain). build123d also cleans after
  booleans, so face counts match the oracle (union of two overlapping boxes = 6 faces). `HasErrors()` → Err with the dump.
  Empty result (no solid) → Err naming the op: for an agent an empty part is always a mistake.
- Metrics: one FFI call returning a shared struct: GProp volume/area, `BRepBndLib::AddOptimal` bbox (no tolerance gap,
  same as build123d `bounding_box(optimal=True)`), `TopExp::MapShapes` counts (dedup by IsSame), solid count,
  face types via `BRepAdaptor_Surface::GetType`, validity via `BRepCheck_Analyzer`.
Rejected:
- `BRepBndLib::Add`: enlarges the box by tolerances, bbox would not match analytic values.
- Booleans without SimplifyResult: split coplanar faces, topology counts differ from the oracle and confuse agents.
- Empty result as Ok: silent wrong output.
Edge cases: disjoint difference keeps A; disjoint union = 2 solids; A − A and disjoint intersection = empty → Err;
apex cone (R2 = 0) is valid with 2 faces; rotation leaves ~1e-16 noise in bbox.
Oracle provenance: scripts in `crates/cad-kernel/tests/oracle/*.py`, run with `oracle/measure.py`; analytic values agree.

## Result
- Built: `Kernel` trait + OCCT impl: `make_box/cylinder/sphere/cone`, `translate`, `rotate` (degrees, axis through a point),
  `union/difference/intersection` (BRepAlgoAPI + SimplifyResult), `metrics()` (valid, volume, area, exact bbox,
  solids/faces/edges/vertices, face types). Every result passes BRepCheck_Analyzer or is an `Err`; empty boolean results are `Err`.
- Checks: 21 in `crates/cad-kernel/tests/core_ops.rs`; volumes, areas, bboxes analytic; seam/pole topology counts from the oracle
  (`tests/oracle/*.py`). All values match to 1e-9 relative.
- Convention: edge counts skip degenerated edges (sphere poles, cone apex), same as build123d.
- Known limits: boolean errors name the op but not the operands (the language layer adds line/col);
  no check sees `metrics().valid == false`, because the API never returns an invalid shape.
