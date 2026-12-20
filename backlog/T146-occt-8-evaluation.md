---
id: T146
title: Evaluate OCCT 8.0.x (and 8.1) through the local build
status: done
priority: 3
depends: [T133]
---

## Goal
FreeCAD marks fillet bugs #31868 and #32309 "fixed in OCC 8.1.0"; the OCCT 8.0.1 notes list a
chamfer crash fix and a boolean-section hang fix (`docs/research-complaints.md`, opportunity 8).
cadai uses 7.9.3 (Homebrew). With the local build (T133), measure whether 8.0.x fixes cadai's
blocked kernel cases and breaks nothing.

## Acceptance criteria
- Build OCCT 8.0.x with the T133 script (version as a parameter); run the gate and all golden
  evals against it; list API changes that broke the shim and fix them behind a version switch.
- Run the checks of blocked kernel tasks (T125 and any other blocked fillet/draft task) against
  8.0.x; write the result per task in Research.
- Decision in Research: switch the default to 8.0.x or stay on 7.9.3, with numbers. The oracle
  (build123d's OCP) version difference is written down (see the next-task note on oracle OCCT).
- If 8.1 is released by then, evaluate it the same way.

## Research
Versions (2026-12-20): tags up to `V8_0_2` (release 2026-11-22); no 8.1 tag or beta, so 8.1
is not evaluated. Homebrew `opencascade` stable is still 7.9.3. The oracle (build123d 0.14.0,
`cadquery-ocp-novtk 8.0.1.1.0`) runs OCCT 8.0.1: newer than cadai's 7.9.3.

Build: 8.0.2 only (the newest 8.0.x; it contains the 8.0.1 fixes). Same toolkits and CMake
options as 7.9.3; 4635 build steps. The sources moved (`src/Standard/` →
`src/FoundationClasses/TKernel/Standard/`), so the marker patch does not apply as is: one
patch queue per version.
- Chosen layout: `third_party/occt/<version>/{patches,src,build,install}`, version from the
  script argument, else `CADAI_OCCT_VERSION`, else 7.9.3; `build.rs` reads the same variable.
  Rejected: one shared `src/build/install` (switching versions = full rebuild, the 7.9.3
  build gone); `OCCT_PREFIX` for 8.0.2 (the occt_build checks treat a prefix as stock OCCT).
- Unknown version: the script fails before any download and lists the known versions.

Shim API breaks on 8.0.2 (all three in `crates/cad-kernel/cpp/shim.cpp`):
1. `TopTools_ListIteratorOfListOfShape.hxx` is gone. Version-neutral fix: the include goes,
   the loop uses `TopTools_ListOfShape::Iterator` (both versions define it).
2. `Standard_Failure` derives from `std::exception`, not `Standard_Transient`: no
   `DynamicType()`. Switch on `OCC_VERSION_HEX`: `ExceptionType()` + `what()` on 8.
3. No `Standard_Failure::Jump()`: the deadline handler uses
   `Standard_ErrorHandler::Abort(Standard_ProgramError)` on 8 (only the types of
   `SignalException` can jump). `with_deadline` tells its jump by `fired`, so the type
   does not matter. The deadline checks (`deadline.rs` 5/5, `draft_hang*`) pass on 8.0.2.

Gate on 8.0.2 (cadai built against it; same shim as on 7.9.3):
- fmt, clippy: green. Golden evals: 28/28 (same as 7.9.3).
- Tests: 1146 pass, 5 fail. 2 are `occt_build` under `OCCT_PREFIX` (expected; with
  `CADAI_OCCT=local CADAI_OCCT_VERSION=8.0.2` all 8 pass). 3 are a real regression:
  `sliver_from_fillet::sliver_from_earlier_fillet_names_that_fillet`,
  `hint_fresh_name::sliver_hint_with_o_{free_is_unchanged,taken_uses_o2}` (T096 model).
  The second R4 fillet over `a.edges() - a.edges(created_by=a)` fails on both versions,
  but on 8.0.2 two web edges that 7.9.3 rounds (the R36.125 arc and the x = 80 line at
  y = 10) fail too, so the diagnosis blames them and not the sliver face. The way out
  (`convex_edges_first_works`) works on both.

Blocked kernel tasks on 8.0.2 (only T125 is a blocked kernel task; T044–T047 are bench):
- T125 has no committed checks (blocked in research). Its 6 criterion programs (both rims,
  −x rim, +x rim; arc written both ways), `cad eval` on 7.9.3 and 8.0.2: identical. Each
  version rounds only the side where the arc starts (+x: 49496.4; reversed arc, −x:
  49496.0); the other 4 fail with the T127 kink error. Matches T125's oracle note (OCP
  8.0.1 has the same loose edge). The T127 checks (`rim_kink_fillet.rs`) pass on 8.0.2.

Decision: stay on 7.9.3 as the default.
- 8.0.2 fixes 0 of the blocked cases (T125: 2/6 programs on both versions).
- It breaks 3 tests (a fillet regression on the T096 model) and fixes none.
- Evals equal (28/28 both).
- Homebrew ships only 7.9.3, so 8.0.2 needs the local build (≈ 4 min, ≈ 670 MB) in every
  checkout and worktree.
- Kept: the shim builds on both versions behind `OCC_VERSION_HEX`, and
  `scripts/build-occt.sh 8.0.2` rebuilds it, so a later 8.x (or Homebrew moving to 8) can
  be checked with one command. The oracle runs 8.0.1, so a build123d value can come from a
  newer kernel than cadai's (the next-task note on the oracle's OCCT applies).

## Result
Done; the default stays OCCT 7.9.3 (Homebrew).
- `scripts/build-occt.sh [VERSION]` builds a pinned version (7.9.3, 8.0.2) into
  `third_party/occt/<version>/`, each with its own patch queue; an unknown version fails
  before any work. `CADAI_OCCT=local CADAI_OCCT_VERSION=8.0.2` links the 8.0.2 build.
- The shim builds on both: 1 version-neutral fix, 2 `OCC_VERSION_HEX` switches (exception
  type/message, deadline jump).
- 8.0.2 vs 7.9.3: evals 28/28 both; tests 3 regressions on 8.0.2 (T096 sliver fillet),
  0 fixes; T125 2/6 programs on both.
- Checks: `occt_build.rs` 8 (pins, per-version queue, version follows the env, unknown
  version). Gate green on Homebrew; `occt_build`, `signals`, `deadline` green on local
  7.9.3 and 8.0.2.
- Known limits: the 8.0.2 gate is not in `scripts/gate.sh` (needs the local build); an
  old `third_party/occt/install` must be rebuilt with the script (build.rs names it).
- Follow-up: T157 (OCCT 8.1, blocked until tagged).
