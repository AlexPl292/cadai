---
id: T133
title: Local OCCT build with a patch queue
status: in-progress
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
(empty)

## Result
(empty)
