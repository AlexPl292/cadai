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
