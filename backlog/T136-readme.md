---
id: T136
title: README - what cadai is, how it works, honest comparison
status: done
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
- Chosen: rewrite `README.md` for users; move the developer setup (build, oracle, GBNF check)
  to `docs/development.md` and link it. Example image: `cad export docs/img/bracket.cad
  docs/img/bracket.png --view iso`; the README's first `cad` block equals `docs/img/bracket.cad`
  (checked), so the image can be regenerated from the shown code.
- Checks (`crates/cad-cli/tests/readme.rs`, uses the `cad` binary): order of H2 sections, FAQ
  questions as H3, image + alt + PNG source, every ```cad block runs `cad eval`, every `cad <cmd>`
  in shell blocks is a command `cad help` lists, MCP/skills setup present, relative links exist,
  every number in the comparison/benchmark sections appears in `advantage.json` or a file linked
  in those sections (decimals match by rounding), a run date from `advantage.md`, the comparison
  table header (5 tools) and rows (6 topics), an honesty H3, text rules (300-1000 words without
  code/tables, paragraphs ≤ 4 lines / 400 chars, 2-3 bold spans, no em dash, ≥ 4 of the 6 search
  keywords in H2/H3).
- Not machine-checked: "each section answers in its first sentence" (editorial; done by hand).
- The owner's Obsidian note "Transliterate Homepage" is outside the repo; the criteria above
  already carry its rules, and only those are applied.
- MCP setup: Claude Code `claude mcp add cadai -- <path>/cad mcp`; Codex `~/.codex/config.toml`
  `[mcp_servers.cadai] command = ..., args = ["mcp"]`.
- Numbers for other tools: build123d from `bench/results/advantage.json` (paired runs); CadQuery
  token density 0.84× and build123d 0.55× from T132 (`backlog/T132-language-density.md`, cited by
  link). OpenSCAD and FreeCAD have no measured benchmark: the table says "not measured".
- Humanizer (blader/humanizer, SKILL.md v5.0.0, **MIT**, (c) 2025 Siqi Chen; not vendored, rules
  applied by hand): no "not X but Y", no one-line closers or staged run-ups, no forced triads, no
  em-dash connectors (checked), no inflated words (robust, crucial, seamless, ...) or sales
  language, no "serves as"/"boasts", bold only 2-3 times (checked), sentence-case headings, no
  chatbot residue, no "the table below ..." narration, no heading repeated in the first sentence,
  claims with a named source.
- Rejected: a generated README (template filled from advantage.json): numbers would stay fresh,
  but the text rules and the honesty block need hand-written prose; the number check keeps a
  hand-written README honest instead.

## Result
- `README.md` rewritten for users: one-line answer, example bracket (`docs/img/bracket.cad`) with
  its preview PNG and real observation, quick start (build, `cad eval`/`export`/`skills`, MCP
  for Claude Code and Codex), architecture and agent properties, comparison table (5 tools, 6
  topics), "Where cadai is not better", benchmark table from `advantage.json` (runs 2026-12-18
  and 2026-12-19), FAQ, status, license. Developer setup moved to `docs/development.md`.
- Checks: `crates/cad-cli/tests/readme.rs`, 11 tests (10 red first, 1 review check).
- Numbers: tasks 28/30 both, input ×1.19; ModelMania 24/30 both, input ×1.41; all 52/60, input
  ×1.32, output ×1.01. Code tokens 0.55 of build123d, 0.84 of CadQuery (T132).
- Known limits: a bench run that changes `advantage.json` makes the number check red until the
  README is updated (→ T150); a number matches anywhere in the cited sources, not in its own row
  (→ T150); no `LICENSE` file (→ T151); "each section answers in its first sentence" is checked
  by hand only.
