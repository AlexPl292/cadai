---
id: T151
title: LICENSE file at the repo root
status: ready
priority: 4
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
(empty)

## Result
(empty)
