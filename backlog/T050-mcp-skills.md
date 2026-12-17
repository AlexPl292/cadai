---
id: T050
title: Agent skills for cadai users, served over MCP (Skills extension, SEP-2640)
status: done
priority: 2
depends: []
---

## Goal
An agent that connects to the cadai MCP server should get the "how to model with cadai" instructions automatically, without the user pasting docs. The MCP Skills extension (`io.modelcontextprotocol/skills`, SEP-2640, Final) lets a server publish skills (Agent Skills format: a directory with `SKILL.md` plus supporting files) through the Resources primitive. The same skills must also work without MCP (CLI users, other agents).

## Acceptance criteria
- Research first, from the spec, not from memory: https://modelcontextprotocol.io/extensions/skills/overview, https://modelcontextprotocol.io/seps/2640-skills-extension, the Agent Skills format (https://agentskills.io), and how Claude Code consumes MCP skills (https://claude.com/docs/connectors/building/skills). Write the exact capability declaration, methods, resource URIs and protocol revision in Research.
- Product skills live in one place in the repo, e.g. `skills/<name>/SKILL.md` (separate from `.agents/skills`, which is for developers of cadai). At least:
  - `cadai-modeling`: the modeling loop (write `.cad`, eval, read the observation, preview, fix), language essentials, selectors, common errors and how to fix them.
  - `cadai-from-drawing`: turning a dimensioned engineering drawing into a `.cad` model and checking it (views, mass with a given density, applying a design change by editing the history).
- The MCP server declares the extension and serves these skills per the spec; supporting files are readable as resources. (Split to T052: needs protocol revision 2026-07-28.)
- Fallbacks from the same source files: `cad skills list` / `cad skills show <name>` in the CLI, and the skill text reachable through the existing MCP spec/help path for clients without the extension.
- Tests: protocol-level test of discovery, list and read against the spec's message shapes (T052); a test that CLI and MCP serve byte-identical skill content; a test that skill files follow the Agent Skills frontmatter rules.
- Benchmark integrity: skills contain no benchmark answers, no task-specific solutions, and nothing from `bench/` or `evals/` expected values. A test scans skill files for numbers/names from `bench/modelmania/manifest.json` answers and `bench/tasks/*/reference.json`.
- Benchmark sessions (`scripts/bench-agent.sh`) give the agent the skills the same way a real user's agent gets them.

## Research

Sources read 2026-12-17: MCP Skills overview, SEP-2640, `server/discover` (draft), agentskills.io/specification, Claude connector skills docs.

Protocol facts (for the split task T052):
- Extension id `io.modelcontextprotocol/skills`. Declaration: `capabilities: {"resources": {}, "extensions": {"io.modelcontextprotocol/skills": {"directoryRead": true}}}` (`{}` = no optional features). It lives in the `server/discover` result of protocol revision `2026-07-28`; every request carries `_meta` (`io.modelcontextprotocol/protocolVersion`, `.../clientInfo`, `.../clientCapabilities`). Claude Code (>= 2.1.331) needs revision 2026-07-28, also over stdio.
- Methods: `skills/list` (`{cursor?}` → `{resultType: "complete", skills: [...], ttlMs, cacheScope, nextCursor?}`), `skills/get` (`{uri}` → `{resultType, skill, ttlMs, cacheScope}`; unknown uri → -32602), `resources/read` (`contents: [{uri, mimeType, text}]`), `resources/list` (may be empty), `resources/directory/read` only with `directoryRead: true`.
- Skill entry: `uri` = `skill://<name>/SKILL.md`, `frontmatter` = the SKILL.md frontmatter as JSON, field by field; `resources` = every file once `{uri, digest: "sha256:<64 lowercase hex>", size: <bytes>}`. `SKILL.md` mimeType `text/markdown`. Limits: 512 files and 16 MiB per skill.
- URI: `skill://<skill-path>/<file-path>`; last segment of the skill path = `frontmatter.name`; relative links resolve against the skill root.

Agent Skills format: directory with `SKILL.md`; YAML frontmatter `name` (1–64, `[a-z0-9-]`, no leading/trailing/double hyphen, equals the directory name), `description` (1–1024 chars, what + when), optional `license`, `compatibility` (<= 500), `metadata` (string map), `allowed-tools`. Body: < 500 lines, < 5000 tokens; references one level deep.

Split (1st split of this goal): the MCP Skills extension needs a new protocol revision (2026-07-28: `server/discover`, per-request `_meta`, `resultType`, ttl/cache fields) next to the 2024–2025 `initialize` revisions the server speaks now. That is its own unit of work with its own protocol tests → T052. This task keeps: skill content, one source in `skills/`, CLI `cad skills`, the MCP fallback through `spec`, frontmatter, integrity and bench wiring.

Chosen approach:
- `skills/<name>/...` is the only source. `cad-cli/build.rs` walks `skills/` and embeds every file with `include_str!`, so a new file cannot be forgotten. CLI and MCP serve the same embedded bytes.
- CLI: `cad skills list` (`<name>: <description>` per line), `cad skills show <name> [file]` (default `SKILL.md`, bytes as stored).
- MCP fallback: `spec` tool gets optional `skill` and `file` arguments; `initialize.instructions` lists the skills. Without arguments `spec` stays the grammar.
- Frontmatter: flat `key: value` lines only (valid YAML plain scalars), so a minimal parser is exact; the frontmatter test enforces this.
- Integrity scan: forbidden numbers = every number of `bench/modelmania/manifest.json` answers, `bench/tasks/*/reference.json` and the `evals/parts/*/expected.json` they point to, that is non-integer or >= 100 (smaller integers are ordinary example sizes). A skill number is a leak when it is a rounding of a forbidden value at its own precision. Forbidden names: bench task directory names and ModelMania titles.
- Bench: `scripts/bench-agent.sh` tells a cadai session to run `cad skills show cadai-modeling` (and `cadai-from-drawing` for ModelMania) — the CLI route a real CLI user's agent has. Fake agent gets `FAKE_AGENT_PROMPT_OUT` to record the prompt for the test.

Rejected: a `skills` MCP tool (the tool budget is 5; `spec` is the progressive-disclosure path); serde_yaml (deprecated crate, flat frontmatter needs no YAML engine); a hand-written file list (drifts from `skills/`).

Edge cases: unknown skill or file → error that lists the known ones; `../` paths are not in the table, so they fail the same way; CRLF not used.

## Result
- Skills: `skills/cadai-modeling/` (SKILL.md + `references/errors.md`), `skills/cadai-from-drawing/SKILL.md`. Every documented claim and the example observation were checked against `cad` (reviewer reran them).
- One source: `crates/cad-cli/build.rs` embeds every non-hidden file of `skills/`. CLI `cad skills list` / `cad skills show <name> [file]`; MCP `spec` with `skill` / `file`; `initialize.instructions` list the skills.
- Bench: cadai sessions are told to run `cad skills show cadai-modeling` (+ `cadai-from-drawing` for ModelMania). Fake agent records the prompt via `FAKE_AGENT_PROMPT_OUT`.
- Checks: 8 in `tests/skills.rs`, 2 in `tests/mcp.rs`. The integrity scan uses every number of answers, references and eval expected values that is non-integer or >= 100; it caught `2.5` in a draft.
- Limits: the MCP Skills extension itself (protocol 2026-07-28) is T052. Small integers (< 100) are not scanned, they are ordinary example sizes. Whether skills shorten live sessions is only visible in the next bench run.
