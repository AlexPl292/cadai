# Golden part evals

Every gate run builds each reference part with cadai and compares its metrics with values from the independent oracle (build123d).

## Layout

```
evals/parts/<name>/
  model.rs        cadai model: `pub fn build<K: Kernel>(k: &K) -> Result<K::Shape, KernelError>`
  oracle.py       the same part in build123d; binds it to `result`
  expected.json   output of oracle/measure.py for oracle.py — never edited by hand, never from cadai
```

Register each `model.rs` in `evals/src/parts.rs` under the directory name.

## Run

- `cargo run -q -p cad-evals` — one line per part, details only on failure, exit 1 on any failure. `scripts/gate.sh` runs it.
- `scripts/regen-expected.sh [name ...]` — regenerate `expected.json` from `oracle.py` (needs `uv`).

## Tolerances

| Metric | Tolerance |
|---|---|
| volume | relative 1e-6 |
| area | relative 1e-6 |
| bbox min/max, each coordinate | absolute 1e-5 mm |
| face, edge, vertex counts | exact |
| face types | exact (`BEZIER` + `BSPLINE` = cadai `spline`; other non-analytic types = `other`) |
| validity | exact |

Source: `TOLERANCES` in `evals/src/lib.rs`.
