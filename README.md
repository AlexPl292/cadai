# cadai

AI-native CAD for LLM agents: a text model language and a Rust engine over the OpenCASCADE (OCCT) B-Rep kernel, with exact solids and STEP output.

![Isometric preview of the example bracket: a plate with rounded corners, four bolt holes and a bored, chamfered boss](docs/img/bracket.png)

An agent writes the model as text, one feature per line:

```cad
t = 8
plate = box(80, 50, t).edges("|Z").fillet(6)
boss = plate.pad(circle(14, at=[40, 25], plane=plate.face(">Z")), 16)
bore = boss.hole(boss.face(">Z"), at=[40, 25, t + 16], diameter=14, through=true)
bolt = cylinder(3, t).move(8, 8, 0)
drilled = bore - bolt.pattern_linear(X, 2, 64).pattern_linear(Y, 2, 34)
result = drilled.edges(">Z", created_by=boss).chamfer(1)
material(result, "aluminum")
expect(result, bbox=[80, 50, 24])
```

`cad eval` answers with a short observation instead of a picture:

```text
part `result`: valid, 1 solid
volume 36939.5 area 12390.6 mass 99.7368 g (2.7 g/cm3)
bbox x 0..80 y 0..50 z 0..24
faces 19 (plane 7, cylinder 10, cone 2), edges 46
features: plate 10, boss 2, bore 1, bolt 4, result 2
select fillet `plate` 4 edges
select hole `bore` 1 face x 26..54 y 11..39 z=24
select chamfer `result` 2 edges x 26..54 y 11..39 z=24
expect ok: bbox
```

## Quick start

You need Rust stable and OCCT (`brew install opencascade` on macOS). The full developer setup is in [docs/development.md](docs/development.md).

```sh
cargo build --release
export PATH="$PWD/target/release:$PATH"
cad eval docs/img/bracket.cad
cad export docs/img/bracket.cad bracket.step   # re-reads the STEP and compares it with the part
cad export docs/img/bracket.cad views.png --view sheet
cad skills show cadai-modeling
cad view docs/img/bracket.cad   # 3D viewer in the browser; reloads when the file changes
```

`cad view` serves on 127.0.0.1 only (`--port N`, `--no-open`). The page turns, pans and zooms the part and has fit, the six standard views and iso. `GET /model` gives the part as JSON: `bbox`, `triangles`, `positions` and `indices` (flat), `edges` (one xyz polyline per B-rep edge, seams left out); after an evaluation error, status 422 and `{"error": ...}`, while the page keeps the last good part.

### MCP server for Claude Code and Codex

The server runs on stdin/stdout and has five tools: `eval`, `inspect`, `export`, `spec`, `history`.

Claude Code:

```sh
claude mcp add cadai -- "$PWD/target/release/cad" mcp
```

Codex, in `~/.codex/config.toml`:

```toml
[mcp_servers.cadai]
command = "/path/to/cadai/target/release/cad"
args = ["mcp"]
```

### Skills

Two skills teach the agent the loop: [cadai-modeling](skills/cadai-modeling/SKILL.md) for parts from sizes, [cadai-from-drawing](skills/cadai-from-drawing/SKILL.md) for parts from a drawing. Copy them into your agent's skills folder, or let the agent read them with `cad skills show <name>`.

## How it works on OpenCASCADE

Four Rust crates, each on top of the one below:

| crate | job |
|---|---|
| `cad-cli` | the `cad` command and the MCP server |
| `cad-lang` | parser, evaluator, error messages, grammar |
| `cad-core` | document, feature history, selectors, transactions |
| `cad-kernel` | OCCT through FFI, validity checks, metrics, export |

What an agent gets from it:

- **Validity after every operation.** `BRepCheck_Analyzer` checks each step. An invalid solid is an error, never an output.
- Wrong results that OCCT reports as success become errors: booleans check volumes, and a fillet or shell that changes nothing fails.
- Selectors by meaning: `faces(">Z")`, `edges("|Z")`, `edges(created_by=boss)`. No face indices, so references survive a size change.
- Errors written for an LLM: line, column, what failed, and a `Hint:` with the next thing to try.
- Transactions: a failed eval changes nothing. The MCP `history` tool undoes an eval or restores a named checkpoint.
- Checks inside the model: `expect(...)` and `material(...)` print `expect ok` or the measured miss.

More detail: [docs/vision.md](docs/vision.md).

### Text to CAD loop

1. Write the whole model, with known sizes or mass as `expect(...)` at the end.
2. Run `cad eval` and read the observation.
3. Fix the first problem only. The failed eval left the model unchanged.
4. Look at `cad export part.cad views.png --view sheet` when the numbers are not enough.
5. Export STEP, STL or GLB.

## Comparison: a build123d alternative for agents

Code size comes from [language density, T132](docs/language-density.md), complaints from [research-complaints.md](docs/research-complaints.md). Measured success and session cost against build123d are under [Benchmark](#benchmark-ai-cad-agents-on-modelmania).

| | cadai | build123d | CadQuery | OpenSCAD | FreeCAD scripting |
|---|---|---|---|---|---|
| Language | own text language | Python | Python | own language | Python |
| Sandbox | no file, network or process access | full Python | full Python | reads files it imports | full Python |
| Kernel | OCCT B-Rep | OCCT B-Rep | OCCT B-Rep | mesh | OCCT B-Rep |
| Errors | line, column, hint; invalid solid is an error | traceback; some wrong results pass as valid | as build123d | line number | traceback |
| Code tokens per part | 0.55 of build123d | baseline | cadai is 0.84 of it (4 parts) | not measured | not measured |
| Benchmark success and session cost | [measured in paired runs](#benchmark-ai-cad-agents-on-modelmania) | baseline | not measured | not measured | not measured |

### Where cadai is not better

- Success and session cost: the verdict under [Benchmark](#benchmark-ai-cad-agents-on-modelmania) comes from the latest runs and says plainly when build123d wins.
- Model prior: the agent already knows build123d from training, while it learns cadai from the skill and the reference in each session.
- build123d has a larger feature set: assemblies, text, threads and drawings. cadai builds one part per model.

## Benchmark: AI CAD agents on ModelMania

Two suites run with `scripts/bench.sh`:

- [SOLIDWORKS Model Mania](bench/modelmania/README.md), the years from 2000 to 2026 that have a reference mass (official or community): the agent reads the drawing, builds the part and matches that mass.
- [Prompt tasks](bench/README.md), from a plain block to a speaker wall mount with tilted faces, countersinks and a shell.

Each unit runs twice with the same agent and prompt: once with cadai, once with build123d. The host scores the saved solid against an independent reference. Each run regenerates the block below.

<!-- bench:begin (generated by `advantage --readme` from bench/results/advantage.json) -->

Paired runs from 2026-12-18 to 2026-12-22 ([advantage.md](bench/results/advantage.md)). Ratios are cadai / build123d; below 1 favours cadai.

| suite | pairs | cadai | build123d | input tokens | output tokens | tool calls | wall time |
|---|---|---|---|---|---|---|---|
| tasks | 160 | 150/160 | 147/160 | 0.96 | 0.86 | 0.83 | 0.75 |
| ModelMania | 194 | 229/262 | 204/262 | 1.31 | 1.02 | 1.22 | 1.04 |
| all | 354 | 379/422 | 351/422 | 1.26 | 1.00 | 1.16 | 1.00 |

- Success: **cadai solves more**, cadai 379/422, build123d 351/422.
- Input tokens: cadai uses 1.26 times the input tokens of build123d over 354 pairs.

<!-- bench:end -->

Run it yourself:

```sh
BENCH_AGENT=claude scripts/bench.sh --suite tasks --limit 4
cargo run -q -p cad-evals --bin advantage -- bench/results --readme README.md
```

## FAQ

### Why not Python?

A Python script can do anything on the host, and an agent pays tokens for imports and builder boilerplate. A cadai model is plain data: it cannot touch files or the network, and the same parts take about half the code tokens. The price is the model prior: LLMs have seen far more build123d than cadai.

### Why OpenCASCADE (OCCT)?

It is the open B-Rep kernel under build123d, CadQuery and FreeCAD. It gives exact solids, fillets and STEP. cadai keeps it behind a Rust trait and adds its own fallbacks where OCCT fillets or shells fail.

### What is the license?

LGPL-2.1-only, the same license family as OCCT.

### What is the status?

Early and moving fast. See the next section.

## Status and limits

- Agents build cadai under fixed rules ([AGENTS.md](AGENTS.md)): checks come first, and every expected value comes from a formula or the build123d oracle, never from cadai.
- Tested on macOS with Homebrew OCCT. No releases yet; the language still changes.
- No GUI. The PNG preview exists only so an agent can look at its result.
- One part per model; no assemblies, threads or text yet.

## License

LGPL-2.1-only: full text in [LICENSE](LICENSE), declared in [Cargo.toml](Cargo.toml).
