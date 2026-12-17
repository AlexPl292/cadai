# Vision

## Goal

An LLM agent describes a mechanical part as text and gets a valid, exact solid with real CAD output (STEP).
Measure of success: on a benchmark of part prompts, agents reach a correct part in few turns and few tokens.

North-star metric: **SOLIDWORKS Model Mania, all years** (T013, T014). A fresh agent with cadai reads the drawing, builds Phase 1, applies the Phase 2 change by editing the model, and matches the official mass. Target: every year, both phases.
Second acceptance case: the owner's speaker wall mount (`bench/tasks/speaker-wall-mount`, T012).

## Non-goals (for now)

- GUI. Rendering exists only so an agent can look at its result.
- Faithful FreeCAD port. Only the subset an agent needs.
- Pure-Rust kernel. OCCT stays behind a trait; replacing it is a later option.

## Architecture

```
cad-cli / cad-mcp        thin surfaces (CLI, MCP stdio server)
        │
cad-lang                 text model language: parser, evaluator, error messages, grammar
        │
cad-core                 document, feature history, selectors, transactions, observation diff
        │
cad-kernel               trait Kernel + OCCT implementation (FFI), validity checks, metrics, export
```

## The model language

A part is a text file (`*.cad`) with a step-by-step feature history: sketch, extrude, cut, fillet, ...
Reasons (from the Sculta study):
- An LLM writes text better than it drives a stateful API.
- The file is diffable, reviewable, and replayable; it is the parametric history.
- A grammar allows constrained decoding.

Direction (T005 decides with evidence, the LLM benchmark validates later):
- Syntax close to what LLMs already know (Python-like, build123d/CadQuery vocabulary).
- Pipeline of operations on named parts.
- Semantic selectors (`edges(top)`, `faces(>Z)`, `edges(created_by=hole1)`), never raw indices.
- Forgiving: common aliases, clear errors with line/col and a hint.

## Agent-native properties

- Transactions: every eval is atomic; an invalid result rolls back.
- Compact observation: ~100-token text diff (validity, volume, bbox, faces/edges, tags).
- Visual feedback: PNG preview of the part.
- Small MCP surface with progressive disclosure of the spec.

## Quality system

- Unit tests in each crate.
- Golden part evals (`evals/`): DSL script + expected metrics from the independent oracle.
- LLM benchmark (later): prompts → agent → geometry compared to reference. Primary product metric.
