# cadai

AI-native mechanical CAD engine: a Rust layer over the OpenCASCADE (OCCT) B-Rep kernel.
Goals and architecture: `docs/vision.md`. Agent workflow: `AGENTS.md`.

## Build from scratch (macOS)

1. Install the C++ toolchain: `xcode-select --install`
2. Install Rust stable: `curl https://sh.rustup.rs -sSf | sh`
3. Install OCCT: `brew install opencascade` (other location: set `OCCT_PREFIX`)
4. In the repo root, build: `cargo build --workspace`
5. Run the quality gate: `scripts/gate.sh`

## Oracle (expected values for checks)

`oracle/` holds an independent reference: build123d, pinned in `oracle/uv.lock`. It is not part of the gate.

1. Install `uv`: `brew install uv`
2. Self-test: `cd oracle && uv run pytest`
3. Measure a part: `uv run measure.py <script.py> [--step out.step]`. The script binds the part to `result`; the output is JSON (volume, area, bbox, counts, validity, face types).
