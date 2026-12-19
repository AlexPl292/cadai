# Local OCCT with a patch queue

Some failures are bugs inside OCCT that no cadai fallback can fix. This directory holds
cadai's fixes to OCCT as a patch queue, and `scripts/build-occt.sh` builds a patched OCCT
from it. All work stays local: no fork, no push.

## Version and license

- OCCT 7.9.3, the same version as Homebrew's `opencascade`. The script pins tag `V7_9_3`
  of `https://github.com/Open-Cascade-SAS/OCCT` with the tarball sha256 of Homebrew's formula.
- OCCT is LGPL 2.1 with the Open CASCADE exception (`LICENSE_LGPL_21.txt` and
  `OCCT_LGPL_EXCEPTION.txt` in the source). The patches here are under the same license.
  A distributed cadai that links the patched OCCT must ship these patches (the
  modified source) with it.

## Build and use

```sh
brew install cmake ninja          # build tools; freetype and tbb come with Homebrew's OCCT
scripts/build-occt.sh             # download, patch, build, install
CADAI_OCCT=local cargo build      # link the local build
CADAI_OCCT=local scripts/gate.sh  # the gate on the local build
```

- Without `CADAI_OCCT=local`, cadai links `OCCT_PREFIX` if set, else Homebrew's OCCT. The
  local build is never picked by accident: an existing install dir does not switch it on.
- `cad_kernel::occt::info()` reports the linked build: version, patch marker, library path.
  The test `crates/cad-kernel/tests/occt_build.rs` checks it against `CADAI_OCCT`.
- Dirs (gitignored): `download/` tarball, `src/` patched source, `build/` CMake build,
  `install/` the result. `install/PATCHES` lists the applied patches.
- The build has only the toolkits that cadai links and their dependencies (no Draw, no
  OpenGL, no Tcl/Tk). It uses TBB and keeps exceptions on, as Homebrew's build does.
- Cost on an 18-core Apple Silicon Mac: the first build takes 3.5 minutes wall time
  (4573 build steps, 34 CPU minutes); disk use is about 670 MB (download 46 MB, source
  293 MB, build 242 MB, install 88 MB). A rerun with no patch change takes 15 s; after a
  patch change it rebuilds only the files that the patch touches.
- The libraries carry absolute install names (`install/lib/...`), so every cadai binary
  finds them without an rpath. Moving the repo needs a rebuild.

## Add a patch

1. Edit a scratch copy of the source and make a unified diff with paths `a/src/...` and
   `b/src/...`, e.g. `diff -ru a b > NNNN-short-name.patch`. Do not keep edits in `src/`:
   every run of the script resets it to the tarball plus the queued patches.
2. Save it as `patches/NNNN-short-name.patch`; the number sets the apply order. Start the
   file with one line that says what the patch fixes and which task needs it.
3. Run `scripts/build-occt.sh`. A patch that does not apply stops the script with its name.
4. Run `CADAI_OCCT=local scripts/gate.sh`.

`0001-cadai-patch-marker.patch` adds `CADAI_OCCT_Patched()`, the marker that tells the
patched build from stock OCCT. Keep it first.
