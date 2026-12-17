---
id: T001
title: Bootstrap workspace, OCCT binding, gate
status: done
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
- **OCCT source: Homebrew `opencascade` 7.9.3 (bottled).** Installs in minutes, no cmake needed, current release.
  Rejected: source build (cmake not installed, ~30+ min build, no gain at this stage).
  `build.rs` reads `OCCT_PREFIX`, else `/opt/homebrew/opt/opencascade`, else `/usr/local/opt/opencascade`.
- **Binding: own `cxx` shim (`crates/cad-kernel/cpp/shim.{h,cpp}` + `src/ffi.rs`).**
  - Rejected `opencascade-sys`/`opencascade-rs`: its default builds OCCT from source (cmake, long build);
    its bridge functions mostly do not return `Result`, so an OCCT exception aborts the process;
    it pins an OCCT version and a wide API we do not control. We need a narrow surface with exception handling everywhere.
  - OCCT's `Standard_Failure` does not derive from `std::exception`, so cxx cannot catch it directly.
    The shim wraps every call in `guarded()`, which rethrows it as `std::runtime_error("<type>: <msg>")`;
    every bridge function returns `Result`, so cxx turns it into `Err`.
- Edge cases:
  - `BRepPrimAPI_MakeBox` raises `Standard_DomainError` for a size `<= Precision::Confusion()` (documented in its header) — used as the exception check.
  - OCCT accepts negative sizes (builds toward −X/−Y/−Z). The API contract is a size, so Rust rejects negative and non-finite input with a hint to translate.
  - Not covered: hardware signals (SIGSEGV) inside OCCT. `OSD::SetSignal` can turn them into exceptions; left for later.

## Result
- Workspace: `cad-kernel` (real), `cad-core`, `cad-lang`, `cad-cli` (stubs).
- `cad-kernel`: `Kernel` trait (`make_box`, `volume`, `is_valid`), `OcctKernel`, `OcctShape`. Every constructed shape passes `BRepCheck_Analyzer` or the call returns `Err`.
- Checks: 4 integration tests (`crates/cad-kernel/tests/box_and_errors.rs`), all analytic.
- `scripts/gate.sh`: fmt, clippy `-D warnings`, test. Clean gate run ≈ 1 min cold, a few seconds warm.
- Known limits: macOS/Homebrew paths only tested; README not run on a clean machine; no signal handling (`OSD::SetSignal`).
