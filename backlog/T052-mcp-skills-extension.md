---
id: T052
title: MCP Skills extension (SEP-2640) on protocol revision 2026-07-28
status: ready
priority: 2
depends: [T050]
---

## Goal
An MCP client that implements the Skills extension (`io.modelcontextprotocol/skills`, SEP-2640, e.g. Claude Code >= 2.1.331) discovers the cadai product skills from `skills/` by itself. The skill files are already served by `cad skills show` and by the MCP `spec` tool (`skill`, `file` arguments); this task adds the protocol route. The extension is specified for MCP revision `2026-07-28`, which replaces the `initialize` handshake with `server/discover` and carries `_meta` on every request; the cadai server (`crates/cad-cli/src/mcp.rs`) speaks 2024-11-05 to 2025-06-18 today and must keep doing so.

Spec pages (read them again before coding; do not work from memory): https://modelcontextprotocol.io/extensions/skills/overview, https://modelcontextprotocol.io/seps/2640-skills-extension, https://modelcontextprotocol.io/specification/draft/server/discover, https://claude.com/docs/connectors/building/skills.

## Acceptance criteria
- `server/discover` returns `supportedVersions` with `2026-07-28` and `capabilities` with `resources` and `extensions: {"io.modelcontextprotocol/skills": {...}}`; the older `initialize` revisions keep working (existing MCP tests stay green).
- `skills/list` returns one entry per directory of `skills/`: `uri` `skill://<name>/SKILL.md`, `frontmatter` equal field by field to the SKILL.md frontmatter, `resources` listing every file of the skill once with `digest` `sha256:<64 lowercase hex>` of the served bytes and `size` in bytes. A test recomputes digests and sizes from the files on disk.
- `skills/get` returns the same entry for a known uri and JSON-RPC error -32602 for an unknown one.
- `resources/read` of every listed uri returns one `contents` item with that uri, `text` byte-identical to the file and to `cad skills show`, `SKILL.md` with mimeType `text/markdown`; an unknown uri gives -32602.
- `resources/list` answers (an empty list is allowed); `resources/directory/read` only if the declaration sets `directoryRead: true`.
- Protocol tests use the spec's message shapes (`resultType`, `ttlMs`, `cacheScope`, request `_meta`).

## Research

## Result
