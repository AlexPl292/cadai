---
id: T151
title: LICENSE file at the repo root
status: done
priority: 1
depends: []
---

## Goal
The workspace declares `LGPL-2.1-only` in `Cargo.toml` and the skills, but the repo has no
`LICENSE` file. Readers and package tools look for one at the root.

## Acceptance criteria
- `LICENSE` at the root holds the full GNU LGPL v2.1 text, unmodified (from gnu.org).
- A test: `LICENSE` exists, contains "GNU LESSER GENERAL PUBLIC LICENSE" and "Version 2.1", and
  the README License section links it.

## Research
- Source: `https://www.gnu.org/licenses/old-licenses/lgpl-2.1.txt`, fetched 2026-12-19:
  501 lines, sha256 `20e50fe7aae3e56378ebf0417d9de904f55a0e61e4df315333e632a4d3555d95`.
  The test pins this hash: "unmodified" becomes a byte check.
- Rejected: copy `third_party/occt/src/LICENSE_LGPL_21.txt`. It is an older gnu.org revision
  (tabs, the old FSF postal address); the criterion asks for the gnu.org text.
- The README test `relative_links_exist` already fails on a link to a missing file, so the
  README link and the file land in the same commit.

## Result
- `LICENSE`: the gnu.org LGPL v2.1 text, byte-identical (sha256 pinned in
  `crates/cad-cli/tests/license.rs`).
- README `## License` links `LICENSE`.
- Checks: 3 tests in `license.rs` (strings, hash, README link). Reviewer: no findings.
