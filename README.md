# cadai

AI-native mechanical CAD engine: a Rust layer over the OpenCASCADE (OCCT) B-Rep kernel.
Goals and architecture: `docs/vision.md`. Agent workflow: `AGENTS.md`.

## Build from scratch (macOS)

1. Install the C++ toolchain: `xcode-select --install`
2. Install Rust stable: `curl https://sh.rustup.rs -sSf | sh`
3. Install OCCT: `brew install opencascade` (other location: set `OCCT_PREFIX`)
4. In the repo root, build: `cargo build --workspace`
5. Run the quality gate: `scripts/gate.sh`
