# Local OCCT with a patch queue

Some failures are bugs inside OCCT that no cadai fallback can fix. This directory holds
cadai's fixes to OCCT as a patch queue per OCCT version, and `scripts/build-occt.sh` builds
a patched OCCT from it. All work stays local: no fork, no push.

## Versions and license

| Version | Tag | Pin | Status |
|---|---|---|---|
| 7.9.3 | `V7_9_3` | sha256 of Homebrew's formula | default; Homebrew's `opencascade` is this version |
| 8.0.2 | `V8_0_2` | sha256 of the GitHub tag archive | evaluated in T146; the shim builds on it |

- Source: `https://github.com/Open-Cascade-SAS/OCCT`, tag archives, checksum checked.
- The oracle (build123d's OCP wheel `cadquery-ocp-novtk 8.0.1.1.0`) runs OCCT 8.0.1, so
  an oracle value can differ from cadai on Homebrew 7.9.3 (see the next-task skill).
- OCCT is LGPL 2.1 with the Open CASCADE exception (`LICENSE_LGPL_21.txt` and
  `OCCT_LGPL_EXCEPTION.txt` in the source). The patches here are under the same license.
  A distributed cadai that links the patched OCCT must ship these patches (the
  modified source) with it.

## Build and use

```sh
brew install cmake ninja          # build tools; freetype and tbb come with Homebrew's OCCT
scripts/build-occt.sh             # download, patch, build, install OCCT 7.9.3
CADAI_OCCT=local cargo build      # link the local 7.9.3 build
CADAI_OCCT=local scripts/gate.sh  # the gate on the local build

scripts/build-occt.sh 8.0.2                               # another pinned version
CADAI_OCCT=local CADAI_OCCT_VERSION=8.0.2 scripts/gate.sh  # the gate on it
```

- The version comes from the script argument, else `CADAI_OCCT_VERSION`, else 7.9.3. An
  unknown version stops the script before any download; it lists the known versions.
- Without `CADAI_OCCT=local`, cadai links `OCCT_PREFIX` if set, else Homebrew's OCCT. The
  local build is never picked by accident: an existing install dir does not switch it on.
- `cad_kernel::occt::info()` reports the linked build: version, patch marker, library path.
  The test `crates/cad-kernel/tests/occt_build.rs` checks it against `CADAI_OCCT` and
  `CADAI_OCCT_VERSION`.
- Dirs: `download/` tarballs (shared by all versions), and per version `<version>/`:
  `patches/` the queue (committed), `src/` patched source, `build/` CMake build, `install/`
  the result, `configure.log` (all gitignored). `install/PATCHES` lists the applied patches.
- The build has only the toolkits that cadai links and their dependencies (no Draw, no
  OpenGL, no Tcl/Tk). It uses TBB and keeps exceptions on, as Homebrew's build does.
- Cost on an 18-core Apple Silicon Mac: the first build of 7.9.3 takes 3.5 minutes wall
  time (4573 build steps, 34 CPU minutes); 8.0.2 has 4635 steps. Disk use is about 670 MB
  per version (download 46 MB, source 293 MB, build 242 MB, install 88 MB). A rerun with no
  patch change takes 15 s; after a patch change it rebuilds only the files that the patch
  touches.
- The libraries carry absolute install names (`<version>/install/lib/...`), so every cadai
  binary finds them without an rpath. Moving the repo needs a rebuild.

## Shim differences between versions

`crates/cad-kernel/cpp/shim.cpp` builds on both versions. Where the OCCT API differs, it
switches on `OCC_VERSION_HEX`:
- OCCT 8 exceptions derive from `std::exception`, not `Standard_Transient`: the type name
  is `ExceptionType()` (7.9: `DynamicType()->Name()`), the message `what()`.
- OCCT 8 has no `Standard_Failure::Jump`: the deadline handler jumps with
  `Standard_ErrorHandler::Abort` and a `Standard_ProgramError`.

## Add a patch

1. Edit a scratch copy of the source and make a unified diff with paths `a/src/...` and
   `b/src/...`, e.g. `diff -ru a b > NNNN-short-name.patch`. Do not keep edits in `src/`:
   every run of the script resets it to the tarball plus the queued patches. OCCT 8 moved
   the sources (`src/Standard/` → `src/FoundationClasses/TKernel/Standard/`), so a patch
   for both versions needs one copy per queue.
2. Save it as `<version>/patches/NNNN-short-name.patch`; the number sets the apply order.
   Start the file with one line that says what the patch fixes and which task needs it.
3. Run `scripts/build-occt.sh <version>`. A patch that does not apply stops the script with
   its name.
4. Run `CADAI_OCCT=local CADAI_OCCT_VERSION=<version> scripts/gate.sh`.

`0001-cadai-patch-marker.patch` adds `CADAI_OCCT_Patched()`, the marker that tells the
patched build from stock OCCT. Keep it first in every queue.

## Add a version

Pin its tag and sha256 in the `case` of `scripts/build-occt.sh`, add `<version>/patches/`
with the marker patch, and add the version to `KNOWN_VERSIONS` in
`crates/cad-kernel/tests/occt_build.rs`.

## Patches

| Patch | Queues | Fixes | Checks |
|---|---|---|---|
| `0001-cadai-patch-marker.patch` | 7.9.3, 8.0.2 | marker only | `crates/cad-kernel/tests/occt_build.rs` |
| `0002-chfi3d-two-corner-periodic-traces.patch` | 7.9.3 | ChFi3d two-stripe corners with a periodic trace: wrong root at a shallow kink (loose edge), fill patch instead of the exact corner next to a seam (T134) | `crates/cad-lang/tests/rim_arc_end_fillet.rs` |
| `0003-chfi3d-shallow-kink-corners.patch` | 7.9.3 | ChFi3d at a kink of 1.4°–5.7°: one stripe run across the kink instead of a corner (loose edge); a fillet × fillet corner curve cut short at a torus seam (T159) | `crates/cad-lang/tests/rim_shallow_kink_fillet.rs` |

Checks of a fix run only when `cad_kernel::occt::info()` reports a patched build of a
version whose queue has the fix; otherwise they skip. Checks that assert a stock defect
skip on such a build.

The autopilot gates (`scripts/autopilot.sh`, `scripts/parallel-autopilot.sh`) run
`scripts/gate.sh` on Homebrew's OCCT, so they skip the checks of a fix. A change to the
queue needs a manual `CADAI_OCCT=local scripts/gate.sh`.
