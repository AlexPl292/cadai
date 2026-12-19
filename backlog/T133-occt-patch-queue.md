---
id: T133
title: Local OCCT build with a patch queue
status: done
priority: 3
depends: []
---

## Goal
Some failures are bugs inside OCCT that no cadai fallback can fix (T125: ChFi3d corner at a
7–15° convex kink of a closed rim). The owner wants to fork OCCT and fix such bugs where it is
not too hard. OCCT is open source (LGPL 2.1 with an exception), so a local patched build is
allowed. All work stays local (no push, no GitHub fork needed).

## Acceptance criteria
- `scripts/build-occt.sh` fetches the OCCT source of the same version as Homebrew's
  (7.9.3, pinned tag + checksum), applies `third_party/occt/patches/*.patch` in order, and builds
  it into `third_party/occt/install/` (gitignored build and install dirs). Only the toolkits
  cadai links are built.
- `cad-kernel`'s build uses the local install when `CADAI_OCCT=local` (or the install dir
  exists, decide and document), else Homebrew. Both work; the gate passes with each.
- `third_party/occt/README.md`: how to add a patch, how to rebuild, the version, the license.
- A trivial first patch (e.g. a comment or a debug trace switch) proves the queue applies.
- Checks: a test that reports which OCCT is linked (version string + patched marker when local).
- Build time and disk use written in Research. If a full build does not fit an iteration,
  split (rule 7) and keep the Homebrew path working.

## Research
- Source: `Open-Cascade-SAS/OCCT` tag `V7_9_3`; the tarball sha256 equals Homebrew's formula
  (`5ecf094e…7d57`). Homebrew builds with TBB, freetype, rapidjson, exceptions on.
- Toolkit selection: all `BUILD_MODULE_*` off, `BUILD_ADDITIONAL_TOOLKITS` = the 18 toolkits
  of `build.rs`; OCCT's CMake adds their full dependencies. TKDESTEP pulls TKXCAF → TKVCAF,
  TKV3d, TKService (freetype), TKHLR, TKCAF/TKLCAF/TKCDF; so Visualization is partly
  built, but no OpenGL, Draw or Tcl/Tk. TBB on, as in Homebrew, to keep parallel BOP behavior.
- Patching: Apple `patch` (BSD 2.0) lacks GNU options; `git apply` in a stage dir outside
  the repo (inside it, paths resolve against the repo root). The patched tree is synced
  into `src/` with `rsync -rc`, so unchanged files keep their mtime → incremental rebuilds.
- Install names: OCCT's default is `@rpath/...`; cadai binaries outside `cad-kernel` have no
  rpath to the install (dyld "Library not loaded"). `CMAKE_INSTALL_NAME_DIR` gives absolute
  ids, as Homebrew's are.
- Selection: explicit `CADAI_OCCT=local` only (decided: an existing install dir must not
  switch the gate silently). Unknown values and a missing install are build errors with
  the fix in the message. `build.rs` exports `CADAI_OCCT_SOURCE`.
- Marker: patch 0001 adds `CADAI_OCCT_Patched()`; the shim finds it with `dlsym` (no link
  dependency, so the shim still loads on stock OCCT). Version comes from the loaded
  library at run time (`OCCT_Version_String_Complete`), library path from `dladdr`.
- Cost (18-core Apple Silicon): first build 207 s wall, 2061 s user; disk ≈ 670 MB
  (download 46 MB, src 293 MB, build 242 MB, install 88 MB). No-op rerun 15 s. Fits one
  iteration, no split.
- Rejected: a git submodule / fork (owner wants local only, 300 MB of history); OCCT's
  `OCC_VERSION_DEVELOPMENT` as marker (it changes the version macros in every header; a
  new symbol leaves all stock code untouched).

## Result
- `scripts/build-occt.sh`: pinned OCCT 7.9.3 (tag + sha256), patch queue applied with
  `git apply`, only cadai's toolkits + deps, install in `third_party/occt/install`
  (absolute install names, `install/PATCHES`). First build 207 s, ≈ 670 MB; no-op rerun 15 s.
- `CADAI_OCCT=local` selects it in `cad-kernel/build.rs`; else `OCCT_PREFIX`, else Homebrew.
- `cad_kernel::occt::{source, info}`: compiled choice, run-time version, patch marker
  (`CADAI_OCCT_Patched` via `dlsym`), TKernel path (`dladdr`). 5 checks in `occt_build.rs`.
- Patch 0001 adds the marker. README: version, license, rebuild, how to add a patch.
- Gate green with Homebrew and with `CADAI_OCCT=local` (28/28 evals each).
- Limits: macOS/Homebrew paths only (freetype, tbb from `brew --prefix`; `sysctl` for
  jobs with an `nproc` fallback). The local-only checks return early on the Homebrew build;
  only a run with `CADAI_OCCT=local` exercises them. Moving the repo needs a rebuild.
