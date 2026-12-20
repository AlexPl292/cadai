---
id: T141
title: Helix and robust thread feature with ISO presets
status: done
priority: 3
depends: []
---

## Goal
Threads are a known pain for agents: several attempts in CadQuery, 6 iterations in an OpenSCAD
tool, union failures that drop the core (`docs/research-complaints.md`, opportunity 5). A
one-line `thread("M6", length=...)` that always gives a valid solid is a direct advantage.

## Acceptance criteria
- `helix(pitch, height, radius, ...)` as a path; `thread(spec, length, external=true|false,
  at=..., modeled=true|false)` with ISO metric coarse/fine presets (M2–M24) and a cosmetic mode
  (`modeled=false`: plain cylinder at the minor/pitch diameter plus a tag) for speed.
- Modeled threads built so the core is never lost (T137 invariants hold).
- Checks: M6×1 external thread over 10 mm: volume against the ISO profile formula (basic
  profile, document the formula and its source); internal thread in a nut; thread on a shaft
  with a chamfered end; errors for unknown specs. Golden part with a bolt and nut (oracle:
  build123d where it can build it, else formula only).
- (from T155) A cadai golden model for `hose_adapter_m24`: move its oracle from
  `bench/tasks/hose_adapter_m24/` to `evals/parts/` and point the reference there. Its flank
  face types (B-spline in the oracle) must match, or document why they cannot.

## Research
API (chosen):
- `helix(pitch, height, radius, lefthand=false, at=[0, 0, 0])`: a sweep path value about +Z
  through `at`, from `at + [radius, 0, 0]`, as build123d `Helix` (2D line on a cylinder,
  3D curve by `BRepLib::BuildCurves3d` with tolerance 1e-9). A helix spine sweeps with the
  exact Frenet frame (build123d `is_frenet=True`), so an axial section stays axial.
  Kernel: `PathSegment::Helix`, the single piece of its path.
- `part.thread(spec, length, at=[0, 0, 0], axis=Z, external=true, modeled=true,
  lefthand=false)` cuts the thread into the part; `internal=true` = `external=false`.
  `threaded_rod(spec, length, ...)` (also `thread(spec, ...)` with the spec first) is a
  threaded rod. Rejected: a thread solid that the agent unions with a core: that union is
  exactly the reported core-loss failure; cadai owns every boolean of the thread instead.
- Presets: ISO 261 coarse and fine pitches, M2–M24 (M7 left out, unsure of its table
  status). Spec "M6" = coarse, "M8x1" (`x`, `X`, `×`, `*`, spaces) = fine.
- Profile: ISO 68-1 basic, H = √3/2·P, minor r1 = R − 5H/8 (root flat P/4), crest flat P/8
  at R, tooth width w(r) = 3P/4 − 2·tan30·(r − r1). Internal = the space of the basic
  external thread (D1 = d1 basic, no clearance).
- Cosmetic (`modeled=false`): a plain cylinder at the pitch diameter d2 = d − 3H/4 (rod;
  shaft turned to d2; hole d2 in a part), faces tagged with the statement name like every
  thread face.

Volume formula (the oracle for every thread check): the thread is screw-invariant, so per
unit length the tooth fills w(r)/P of each circle of radius r: V(L) = π r1² L + L/P · 2π ∫
r·w(r) dr over r1..R. Also exact for a rotationally symmetric envelope (chamfer): integrate
the same density over the envelope's (r, z) region. Source: the T155 derivation
(`evals/tests/hose_reference.rs`).

Kernel probes (cadai OCCT 7.9.3 and the oracle's OCP 8.0.1 alike):
- A cylinder whose end circles cross the helical flanks (trimming the tooth to R and to L
  at once) makes the boolean return the cylinder unchanged or the core alone, valid=True:
  the blog's silent loss. Ruled-surface flanks (bd_warehouse style) fail the same way.
- Works: trim to the major radius first with a cylinder that ends past the tooth, then to
  the length with a wider cylinder (rel. error 4e-7 against the formula). The crest is then
  an exact cylinder: a shaft of the major diameter coincides with it, and `shaft − (band −
  screw)` works, chamfered tip included (C1: −4e-7).
- A core that ends inside the tooth's ends, and cylinder seams in the plane of the tooth's end
  faces (helix start and end angles), made the union invalid for some lengths (5, 7, 12 of
  M6): core and trim cylinders now end past the tooth and have their seam midway between
  the tooth's end angles. Then all presets M2–M24 (coarse and fine) at 7.3 and 13 mm work.
- Every thread result is checked against the formula (rel. 1e-4); T137 checks run on each
  boolean through the retry ladder.

Hose adapter (from T155): its oracle moves to `evals/parts/hose_adapter_m24/` and is rebuilt
with the same groove construction, so the crest is the body's own cylinder (was a B-spline
swept face). Flank face types stay B-spline in both (2 flank faces); the old oracle's third
B-spline face was the swept crest. New oracle: 36 faces, 89 edges, volume 6e-8 from the
formula.

Edge cases: lengths below one pitch (0.3 mm works), left-hand, any axis (rotate +Z onto it),
`at` on the part, a pre-drilled minor-diameter hole (coincident cylinders: works), a thread
up to a shoulder (coplanar groove end), an unknown spec, zero length, an internal rod.

## Result
- Built: kernel `PathSegment::Helix` (Frenet sweep along a build123d-style helix);
  `helix(...)`; `part.thread(spec, length, ...)`, `threaded_rod(...)` (also
  `thread("M6", ...)`, `thread(part=s, ...)`) in `crates/cad-lang/src/eval/thread.rs`;
  ISO 261 presets M2–M24 coarse + fine; cosmetic mode; reference, skill and features docs.
- Never a silent wrong thread: each boolean runs the T137 checks in the retry ladder, the
  trimmed screw must lie inside the major radius, and every thread result must match the
  ISO profile volume (rel. 1e-4; measured 4e-7). Before the cut, the part must fit: no
  material between R and R + P around the axis (external), material between r1 and R
  except end chamfers up to the thread depth.
- Numbers: M6×10 rod 229.572 mm³ (formula 229.5720); chamfered shaft and nut on formula to
  4e-7; all presets at 7.3 and 13 mm build. M6 thread ≈ 2–3 s in a debug build.
- Golden parts (31/31 evals): `hose_adapter_m24` (oracle moved from `bench/tasks`, rebuilt
  with the same groove construction; flanks B-spline in both, 36 faces), `m6_bolt`,
  `m6_nut`, exact counts.
- Known limits: thread ends are flat (no runout); a part chamfered before the thread can
  keep one crest face split along the trim cylinder's seam (one face more than build123d,
  same solid: cadai does not merge faces next to faces both operands share). The bolt model
  cuts its tip chamfer after the thread. Helix axis is +Z only (rotate the solid).
