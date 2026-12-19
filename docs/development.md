# Development

Goals and architecture: [vision.md](vision.md). Agent workflow: [AGENTS.md](../AGENTS.md).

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

## GBNF check (constrained-decoding grammar)

`grammar/check/` runs `grammar/cad.gbnf` under llama.cpp's own GBNF engine (`test-gbnf-validator`, pinned commit in `grammar/check/llama_gbnf.py`). It is not part of the gate.

- Run: `cd grammar/check && uv run pytest`. The first run downloads llama.cpp and builds the validator into `grammar/check/.cache/` (needs network and a C++ compiler, ~30 s); later runs take under a second.
- It accepts every `grammar/examples/*.cad` and rejects every `grammar/invalid/*.cad`. The gate test `grammar_invalid_programs_are_parse_errors` checks that the cadai parser rejects the same invalid programs.
- After a change to the language syntax, update `grammar/cad.gbnf` and add the new syntax to an example.

## README example image

The first model in `README.md` equals `docs/img/bracket.cad` (a test checks it). After a change, regenerate the image:

```sh
cad export docs/img/bracket.cad docs/img/bracket.png --view iso
```
