---
id: T052
title: MCP Skills extension (SEP-2640) on protocol revision 2026-07-28
status: done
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

Sources read 2026-12-17: skills overview, SEP-2640 (first ~60 %), draft `server/discover`, draft `basic/versioning`, draft stdio transport, Claude connector skills docs. The draft schema could not be fetched (permission).

Facts used:
- Dual-era server: a request with `_meta["io.modelcontextprotocol/protocolVersion"]` is served statelessly by the modern revision; `initialize` selects legacy semantics. Client probes with `server/discover` first; any non-modern error → falls back to `initialize`.
- Unsupported version → error `-32022` "Unsupported protocol version", `data: {supported, requested}` (versioning page example; schema unverified).
- Discover result: `resultType: "complete"`, `supportedVersions`, `capabilities`, `_meta["io.modelcontextprotocol/serverInfo"]`, `instructions`, `ttlMs`, `cacheScope` (`public`/`private`).
- Skills list/get/resources/read results: `resultType`, `ttlMs`, `cacheScope` MUST. Entry: `uri`, `frontmatter`, `resources` (`{uri, digest, size}`; SKILL.md included; Claude rejects `"dynamic"`). Unknown skill/file → -32602.

Chosen approach:
- `mcp.rs`: before dispatch, read the request `_meta` version. Present and unsupported → -32022 for any method. Present and `2026-07-28` → add `resultType: "complete"` to the result object. Old clients see no change.
- New methods `server/discover`, `skills/list`, `skills/get`, `resources/read`, `resources/list` (empty). Served in both eras (harmless; only discover declares them).
- `directoryRead` not declared (`{}`): the skills have one level of files and the manifest lists them all; `resources/directory/read` stays an unknown method.
- Digest with the `sha2` crate at runtime over the embedded bytes. The test recomputes with system `shasum`, an independent implementation.
- mimeType: `.md` → `text/markdown`, other → `text/plain`.
- `ttlMs` 3600000, `cacheScope` `public`: content is compiled into the binary.

Rejected: a hand-written SHA-256 (more code to trust); listing skill files in `resources/list` (allowed empty; avoids duplicating the manifest); requiring `_meta` on modern-only methods (the spec does not say a server must reject it).

Edge cases: `..` in a uri, a directory uri, a non-`skill://` uri, a supporting file passed to `skills/get` → -32602.

## Result
- `cad mcp` serves two eras. `initialize` (2024-11-05 to 2025-06-18) works as before. A request with `_meta` version `2026-07-28` is served statelessly and its result gets `resultType: "complete"`. Any other `_meta` version returns -32022 with `data.supported` and `data.requested`.
- New methods: `server/discover` (tools, resources and the skills extension `{}`), `skills/list`, `skills/get`, `resources/read` (`skill://<name>/<file>`), `resources/list` (empty). Results carry `ttlMs` 3600000 and `cacheScope` `public`.
- Digests: `sha2` over the embedded bytes. The test checks them against the system `shasum`.
- Checks: 9 in `crates/cad-cli/tests/mcp_skills.rs`. 7 failed first. The legacy guard and the review check do not count here: the legacy guard passed on the stub, and the review check failed later.
- Known limits:
  - `directoryRead` is not declared, so `resources/directory/read` is an unknown method.
  - `.md` files use the `text/markdown` mimeType, and every other file uses `text/plain`.
  - No real Claude Code client was used for this test. The draft schema was not read, so code -32022 comes only from the versioning page example.
  - The modern era also accepts requests without `_meta`, as legacy requests.
