---
id: T136
title: README - what cadai is, how it works, honest comparison
status: ready
priority: 2
depends: [T130]
---

## Goal
A reader (human or agent) who opens the repo understands in 30 seconds what cadai is, who it is
for, how to use it, and why to pick it over build123d / CadQuery / OpenSCAD / FreeCAD scripting.
No promotion yet (no posts on Reddit or elsewhere); only the README.

## Acceptance criteria
- `README.md` at the repo root, structure (owner's site rules, Obsidian note
  "Transliterate Homepage", section Текст/Структура):
  1. H1 + one-line answer: what cadai is (AI-native CAD for LLM agents, Rust over OCCT B-Rep).
  2. A short model example (`.cad` source) and its result (PNG preview from `cad`, committed
     under `docs/img/`, with alt text).
  3. Quick start: build, `cad run`, MCP setup for Claude Code / Codex; skills.
  4. How it works: architecture (kernel, core, lang, cli/mcp), validity after every op,
     selectors, errors for LLMs, transactions. Lists and H2/H3, not prose.
  5. Comparison table: cadai vs build123d vs CadQuery vs OpenSCAD vs FreeCAD scripting
     (language, safety/sandbox, kernel, errors, LLM token cost, benchmark results).
     Benchmark numbers come only from `bench/results/advantage.md` (T130), with the date; no
     claim without a number or a source. Where cadai is not better, say so (honesty block).
  6. Benchmark: ModelMania + speaker mount results, how to run `scripts/bench.sh`.
  7. FAQ (H2, questions as H3): why not Python, why OCCT, license, status.
  8. Status and limits; license.
- Text rules: each section answers in its first sentence; paragraphs ≤ 4 lines; no walls of
  text — lists and tables carry most content; bold 2–3 times per page; 300–1000 words without
  code and tables. Keywords for search (e.g. "AI CAD", "LLM CAD", "text to CAD", "CadQuery
  alternative", "build123d alternative", "OpenCASCADE Rust") appear naturally in H2/H3, at most
  one per paragraph, never as a keyword list.
- Humanizer pass: apply the rules of blader/humanizer (https://github.com/blader/humanizer, a
  skill that removes signs of AI-written text: inflated words, rule-of-three, em-dash chains,
  "not just X but Y", vague claims, ...). Read its SKILL.md, write the rules you applied and
  its license in Research. Do not vendor its files unless the license allows it.
- Checks: a test that every number in the README comparison/benchmark sections appears in
  `bench/results/advantage.json` or a cited file; every code block in the README evaluates with
  `cad` (doc test); every relative link and image path exists.

## Research
(empty)

## Result
(empty)
