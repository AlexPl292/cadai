---
id: T001
title: Bootstrap workspace, OCCT binding, gate
status: in-progress
priority: 1
depends: []
---

## Goal
A Cargo workspace that links OCCT from Rust, plus the single quality gate every later task uses.

## Acceptance criteria
- OCCT is available locally (Homebrew `opencascade` or a source build); the choice and the reason are in Research.
- Binding approach chosen after comparing at least: `opencascade-rs`/`opencascade-sys`, own `cxx` shim over needed OCCT classes. Reason written.
- Workspace crates exist: `cad-kernel`, `cad-core`, `cad-lang`, `cad-cli` (empty stubs allowed except `cad-kernel`).
- `cad-kernel` test: box 2×3×4 has volume 24 (±1e-9) and passes `BRepCheck_Analyzer`. Provenance: analytic.
- `cad-kernel` test: an OCCT exception inside a kernel call returns `Err`, does not abort the process.
- `scripts/gate.sh` runs `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace`; exits non-zero on any failure.
- `README.md` has a 5-line "build from scratch" section that works on a clean macOS checkout.

## Research

## Result
