# Journal

Append-only. One entry per iteration, newest at the bottom. Format:

```
## YYYY-MM-DD TXXX <title> — done | blocked | partial
- Built: ...
- Checks: N new (unit/eval), provenance: analytic | oracle
- Gate: green, X s
- Review: N findings, M fixed
- Decisions: ...
- Lessons / workflow changes: ...
```

## 2026-12-17 — workflow created
- Built: AGENTS.md (constitution), `next-task` skill, `reviewer` agent, backlog T001–T009, autopilot script.
- Decisions: Rust agent-native layer over OCCT; text model language (`*.cad`) with feature history; build123d as independent oracle; LLM benchmark (T009) becomes the main metric once it exists.

## 2026-12-17 T001 Bootstrap workspace, OCCT binding, gate — done
- Built: Cargo workspace (4 crates), `cad-kernel` with `Kernel` trait + `OcctKernel` over own `cxx` shim, `scripts/gate.sh`, README build section.
- Checks: 4 integration tests, provenance analytic (box volumes) and OCCT header doc (`Standard_DomainError` on flat box).
- Gate: green, ~1 min cold.
- Review: 4 findings (all minor), 3 fixed in code; 1 (empty Research) fixed when closing.
- Decisions: Homebrew OCCT 7.9.3 over source build; own cxx shim over opencascade-sys (exceptions abort there, source build needs cmake). Negative box sizes rejected in Rust (OCCT accepts them).
- Lessons / workflow changes:
  - The test commit cannot pass the full gate (checks must be red). Clarified: test commit needs fmt + clippy green and only the new checks failing.
  - The stub returned `Err("not implemented")`, so the negative check `is_err()` passed before any implementation (reviewer finding). The check was strengthened after the fact (asserts the error names the argument). Workflow now asks stubs to `todo!()` so every new check fails first.
- Follow-ups: T010 (OCCT signal safety).

## 2026-12-17 T002 Independent oracle (build123d) — done
- Built: `oracle/` uv project pinned to build123d 0.14.0, `measure.py` (JSON metrics + STEP export), README section.
- Checks: 10 pytest checks (7 in the test commit, 3 added after review), provenance analytic.
- Gate: green; oracle self-test ~10 s, not in the gate (per criteria).
- Review: 3 findings (STEP write failure gave a traceback, `sys.exit()` in a script escaped, empty part accepted as reference), 3 fixed, each with a new check seen red first.
- Decisions: script contract = global `result` (Shape or BuildPart); user errors are one line on stderr, no traceback; empty parts are rejected so zero metrics never become expected values.
- Notes: commit 6c2273f (workflow, Codex support) landed from outside this iteration between orientation and the test commit; not touched.
- Workflow change: next-task Verify phase now runs the oracle self-test when `oracle/` changes. Reason: the oracle is outside the gate, so a broken oracle would go unnoticed until a later task authors expected values with it.

## 2026-12-17 T003 Kernel v0 - primitives, transforms, booleans, metrics — done
- Built: cylinder/sphere/cone, translate/rotate, union/difference/intersection, one-call `metrics()`.
- Checks: 18 in the test commit + 3 from review (each seen red first); provenance analytic, topology counts from the oracle.
- Gate: green, ~3 s warm.
- Review: 5 minor findings (hints, long numbers in errors, near-equal cone radii, invalid-result branch untested), all fixed with checks; operand naming in boolean errors deferred to the language layer.
- Decisions: OCCT placement conventions at kernel level (box at corner, cylinder/cone on z=0, sphere centered); SimplifyResult after every boolean so face counts match build123d; empty boolean result = Err; degenerated edges not counted.
- Lessons: the oracle caught an edge-count convention gap (degenerated edges) that analytic reasoning missed. Oracle scripts stay next to the tests so the values are reproducible.
- Workflow change: Review phase now says how to fix a finding that needs a new check (red `test(TXXX)` commit first).

## 2026-12-17 T004 Golden part eval harness — done
- Built: `cad-evals` crate (runner lib + binary), 3 golden parts (`plate_with_holes`, `flanged_bushing`, `rounded_block`), `scripts/regen-expected.sh`, gate step `== evals`.
- Checks: 24 (23 in the test commit + 1 from review, seen red first); provenance oracle (build123d 0.14.0), plate/bushing cross-checked analytically (4000 − 90π, 972π, area 678π).
- Gate: green; evals 3/3 ok.
- Review: 5 minor findings. Fixed: missing-file hints (with check), doubled `expected.json:` prefix, regen script left files 0600. Not fixed: NaN on zero expected volume (unreachable for valid solids), test scratch dirs not removed (harmless).
- Decisions: models are generic `build<K: Kernel>` Rust files registered in `evals/src/parts.rs` via `#[path]`; tolerances live in the runner, not in `expected.json` (that file stays pure oracle output); build123d BEZIER+BSPLINE map to cadai `spline`, other non-analytic types to `other`.
- Notes: the layout check passed on the stub because the part data lands in the test commit itself; it was red on the base commit.
- Lessons / workflow changes: none needed; the phases fit this task.
