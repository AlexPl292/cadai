---
id: T050
title: Agent skills for cadai users, served over MCP (Skills extension, SEP-2640)
status: ready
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
- The MCP server declares the extension and serves these skills per the spec; supporting files are readable as resources.
- Fallbacks from the same source files: `cad skills list` / `cad skills show <name>` in the CLI, and the skill text reachable through the existing MCP spec/help path for clients without the extension.
- Tests: protocol-level test of discovery, list and read against the spec's message shapes; a test that CLI and MCP serve byte-identical skill content; a test that skill files follow the Agent Skills frontmatter rules.
- Benchmark integrity: skills contain no benchmark answers, no task-specific solutions, and nothing from `bench/` or `evals/` expected values. A test scans skill files for numbers/names from `bench/modelmania/manifest.json` answers and `bench/tasks/*/reference.json`.
- Benchmark sessions (`scripts/bench-agent.sh`) give the agent the skills the same way a real user's agent gets them.

## Research

## Result
