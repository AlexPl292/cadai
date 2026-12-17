//! T052: the MCP Skills extension (`io.modelcontextprotocol/skills`, SEP-2640) on protocol
//! revision 2026-07-28 (`server/discover`, request `_meta`), next to the older `initialize`
//! revisions.
//!
//! Provenance of expected values:
//! - message shapes, method names, error codes (-32602 unknown skill or file, -32022
//!   unsupported protocol version with `data.supported` / `data.requested`) and field names:
//!   modelcontextprotocol.io pages `extensions/skills/overview`, `seps/2640-skills-extension`,
//!   `specification/draft/server/discover`, `specification/draft/basic/versioning`
//!   (read 2026-12-17);
//! - skill entries, digests and sizes: the files in `skills/` on disk; digests from the
//!   system `shasum -a 256`, sizes from the file metadata, frontmatter parsed here from the
//!   SKILL.md text; file text byte-identical to `cad skills show`.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{json, Value};

const MODERN: &str = "2026-07-28";
const EXT: &str = "io.modelcontextprotocol/skills";

struct Server {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: i64,
}

impl Server {
    fn start() -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_cad"))
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("start cad mcp");
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        Server {
            child,
            stdin,
            stdout,
            next_id: 1,
        }
    }

    /// Sends a request and returns the whole response; checks `jsonrpc` and `id`.
    fn raw(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.stdin, "{msg}").unwrap();
        self.stdin.flush().unwrap();
        let mut line = String::new();
        let n = self.stdout.read_line(&mut line).unwrap();
        assert!(n > 0, "server closed stdout");
        let resp: Value =
            serde_json::from_str(&line).unwrap_or_else(|e| panic!("bad JSON `{line}`: {e}"));
        assert_eq!(resp["jsonrpc"], "2.0", "{resp}");
        assert_eq!(resp["id"], id, "response id: {resp}");
        resp
    }

    /// A 2026-07-28 request: `params` plus the required request `_meta`.
    fn modern(&mut self, method: &str, params: Value) -> Value {
        let mut p = params;
        p["_meta"] = meta(MODERN);
        self.raw(method, p)
    }

    /// A 2026-07-28 request that must succeed; returns its result.
    fn ok(&mut self, method: &str, params: Value) -> Value {
        let r = self.modern(method, params.clone());
        r.get("result")
            .unwrap_or_else(|| panic!("{method} {params}: no result: {r}"))
            .clone()
    }

    /// A 2026-07-28 request that must fail; returns the error code.
    fn err(&mut self, method: &str, params: Value) -> i64 {
        let r = self.modern(method, params.clone());
        assert!(
            r.get("result").is_none(),
            "{method} {params} must fail: {r}"
        );
        r["error"]["code"]
            .as_i64()
            .unwrap_or_else(|| panic!("{method} {params}: error code: {r}"))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn meta(version: &str) -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": version,
        "io.modelcontextprotocol/clientInfo": {"name": "test", "version": "0"},
        "io.modelcontextprotocol/clientCapabilities": {},
    })
}

/// `resultType`, `ttlMs` and `cacheScope` of a cacheable 2026-07-28 result.
fn assert_cacheable(what: &str, r: &Value) {
    assert_eq!(r["resultType"], "complete", "{what}: {r}");
    assert!(r["ttlMs"].as_u64().is_some(), "{what}: ttlMs: {r}");
    let scope = r["cacheScope"].as_str().unwrap_or("");
    assert!(
        scope == "public" || scope == "private",
        "{what}: cacheScope: {r}"
    );
}

fn skills_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills")
}

/// Skill directory names on disk, sorted.
fn skill_names() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(skills_dir())
        .unwrap()
        .map(|e| e.unwrap())
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| !n.starts_with('.'))
        .collect();
    v.sort();
    v
}

/// Files of one skill, relative to its directory with `/` separators, sorted.
fn skill_files(name: &str) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.file_name().unwrap().to_string_lossy().starts_with('.') {
                continue;
            }
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let rel: Vec<String> = p
                    .strip_prefix(base)
                    .unwrap()
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                out.push(rel.join("/"));
            }
        }
    }
    let base = skills_dir().join(name);
    let mut out = Vec::new();
    walk(&base, &base, &mut out);
    out.sort();
    out
}

/// Frontmatter of a SKILL.md as a JSON object of strings.
fn frontmatter(text: &str) -> Value {
    let rest = text.strip_prefix("---\n").expect("SKILL.md frontmatter");
    let end = rest.find("\n---\n").expect("frontmatter end");
    let mut map = serde_json::Map::new();
    for line in rest[..end].lines() {
        let (k, v) = line.split_once(": ").expect("`key: value`");
        map.insert(k.to_string(), Value::String(v.to_string()));
    }
    Value::Object(map)
}

/// `sha256:<hex>` of a file, from the system `shasum`.
fn shasum(path: &Path) -> String {
    let o = Command::new("shasum")
        .args(["-a", "256"])
        .arg(path)
        .output()
        .expect("run shasum");
    assert!(o.status.success(), "shasum {}", path.display());
    let out = String::from_utf8(o.stdout).unwrap();
    format!("sha256:{}", out.split_whitespace().next().unwrap())
}

/// The entry `skills/list` must give for skill `name`, built from the disk.
fn expected_entry(name: &str) -> Value {
    let dir = skills_dir().join(name);
    let skill_md = std::fs::read_to_string(dir.join("SKILL.md")).unwrap();
    let resources: Vec<Value> = skill_files(name)
        .iter()
        .map(|f| {
            let p = dir.join(f);
            json!({
                "uri": format!("skill://{name}/{f}"),
                "digest": shasum(&p),
                "size": std::fs::metadata(&p).unwrap().len(),
            })
        })
        .collect();
    json!({
        "uri": format!("skill://{name}/SKILL.md"),
        "frontmatter": frontmatter(&skill_md),
        "resources": resources,
    })
}

/// A skill entry with its `resources` sorted by uri, for comparison.
fn normalized(entry: &Value) -> Value {
    let mut e = entry.clone();
    let mut res: Vec<Value> = e["resources"]
        .as_array()
        .unwrap_or_else(|| panic!("resources array: {entry}"))
        .clone();
    res.sort_by(|a, b| a["uri"].as_str().cmp(&b["uri"].as_str()));
    e["resources"] = Value::Array(res);
    e
}

#[test]
fn discover_declares_the_skills_extension() {
    let mut s = Server::start();
    let r = s.ok("server/discover", json!({}));
    assert_cacheable("server/discover", &r);
    let versions: Vec<&str> = r["supportedVersions"]
        .as_array()
        .unwrap_or_else(|| panic!("supportedVersions: {r}"))
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(versions.contains(&MODERN), "{r}");
    assert!(r["capabilities"]["resources"].is_object(), "{r}");
    assert!(r["capabilities"]["tools"].is_object(), "{r}");
    assert!(r["capabilities"]["extensions"][EXT].is_object(), "{r}");
    assert_eq!(
        r["_meta"]["io.modelcontextprotocol/serverInfo"]["name"], "cadai",
        "{r}"
    );
    assert!(r["instructions"].as_str().is_some_and(|t| !t.is_empty()));
}

#[test]
fn unsupported_version_is_error_32022() {
    let mut s = Server::start();
    let r = s.raw("server/discover", json!({"_meta": meta("1900-01-01")}));
    assert_eq!(r["error"]["code"], -32022, "{r}");
    assert_eq!(r["error"]["data"]["requested"], "1900-01-01", "{r}");
    let supported = r["error"]["data"]["supported"].as_array().cloned();
    assert!(supported.is_some_and(|v| v.contains(&json!(MODERN))), "{r}");
    // The same rule holds for any method, not only discovery.
    let r = s.raw("skills/list", json!({"_meta": meta("1900-01-01")}));
    assert_eq!(r["error"]["code"], -32022, "{r}");
}

#[test]
fn non_string_version_error_names_what_was_sent() {
    let mut s = Server::start();
    let r = s.raw(
        "server/discover",
        json!({"_meta": {"io.modelcontextprotocol/protocolVersion": 20260728}}),
    );
    assert!(r.get("result").is_none(), "{r}");
    let message = r["error"]["message"].as_str().unwrap_or("");
    assert!(
        message.contains("20260728"),
        "error must name the sent value: {r}"
    );
}

#[test]
fn modern_tool_calls_work_without_initialize() {
    let mut s = Server::start();
    let r = s.ok("tools/list", json!({}));
    assert_eq!(r["resultType"], "complete", "{r}");
    assert!(r["tools"].as_array().is_some_and(|t| t.len() == 5), "{r}");
    let r = s.ok(
        "tools/call",
        json!({"name": "eval", "arguments": {"source": "result = box(10, 20, 30)"}}),
    );
    assert_eq!(r["resultType"], "complete", "{r}");
    assert_eq!(r["isError"], false, "{r}");
    // box(10, 20, 30): volume 6000 (analytic).
    assert!(
        r["content"][0]["text"].as_str().unwrap().contains("6000"),
        "{r}"
    );
}

#[test]
fn skills_list_matches_the_skill_files_on_disk() {
    let mut s = Server::start();
    let r = s.ok("skills/list", json!({}));
    assert_cacheable("skills/list", &r);
    assert!(r.get("nextCursor").is_none_or(Value::is_null), "{r}");
    let skills = r["skills"]
        .as_array()
        .unwrap_or_else(|| panic!("skills array: {r}"));
    let names = skill_names();
    assert_eq!(skills.len(), names.len(), "one entry per skill: {r}");
    let mut by_uri = BTreeMap::new();
    for e in skills {
        let uri = e["uri"].as_str().unwrap_or_else(|| panic!("uri: {e}"));
        assert!(by_uri.insert(uri.to_string(), e).is_none(), "dup {uri}");
    }
    for name in &names {
        let want = expected_entry(name);
        let uri = want["uri"].as_str().unwrap();
        let got = by_uri
            .get(uri)
            .unwrap_or_else(|| panic!("no entry {uri}: {r}"));
        let uris: Vec<&str> = got["resources"]
            .as_array()
            .unwrap_or_else(|| panic!("resources: {got}"))
            .iter()
            .filter_map(|x| x["uri"].as_str())
            .collect();
        let unique: BTreeSet<&str> = uris.iter().copied().collect();
        assert_eq!(uris.len(), unique.len(), "each file once: {got}");
        for res in got["resources"].as_array().unwrap() {
            let d = res["digest"].as_str().unwrap_or("");
            let hex = d.strip_prefix("sha256:").unwrap_or("");
            assert!(
                hex.len() == 64
                    && hex
                        .chars()
                        .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
                "digest format: {res}"
            );
        }
        assert_eq!(normalized(got), normalized(&want), "entry of {name}");
    }
}

#[test]
fn skills_get_returns_the_list_entry_or_32602() {
    let mut s = Server::start();
    let list = s.ok("skills/list", json!({}));
    for entry in list["skills"].as_array().unwrap() {
        let r = s.ok("skills/get", json!({"uri": entry["uri"]}));
        assert_cacheable("skills/get", &r);
        assert_eq!(&r["skill"], entry, "skills/get {}", entry["uri"]);
    }
    for bad in [
        json!({"uri": "skill://no-such-skill/SKILL.md"}),
        json!({"uri": "skill://cadai-modeling/references/errors.md"}),
        json!({"uri": 5}),
        json!({}),
    ] {
        assert_eq!(s.err("skills/get", bad.clone()), -32602, "{bad}");
    }
}

#[test]
fn resources_read_serves_every_skill_file_byte_for_byte() {
    let mut s = Server::start();
    for name in skill_names() {
        for file in skill_files(&name) {
            let uri = format!("skill://{name}/{file}");
            let disk = std::fs::read_to_string(skills_dir().join(&name).join(&file)).unwrap();
            let cli = Command::new(env!("CARGO_BIN_EXE_cad"))
                .args(["skills", "show", &name, &file])
                .output()
                .unwrap();
            assert!(cli.status.success());
            let r = s.ok("resources/read", json!({"uri": uri}));
            assert_cacheable("resources/read", &r);
            let contents = r["contents"].as_array().unwrap_or_else(|| panic!("{r}"));
            assert_eq!(contents.len(), 1, "{r}");
            let c = &contents[0];
            assert_eq!(c["uri"], uri.as_str(), "{r}");
            let text = c["text"].as_str().unwrap_or_else(|| panic!("text: {r}"));
            assert!(text == disk, "{uri} differs from the file");
            assert!(text.as_bytes() == cli.stdout, "{uri} differs from the CLI");
            if file == "SKILL.md" {
                assert_eq!(c["mimeType"], "text/markdown", "{r}");
            } else {
                assert!(c["mimeType"].as_str().is_some(), "{r}");
            }
        }
    }
    for bad in [
        "skill://cadai-modeling/no-such-file.md",
        "skill://no-such-skill/SKILL.md",
        "skill://cadai-modeling/../cadai-from-drawing/SKILL.md",
        "skill://cadai-modeling/references",
        "file:///etc/passwd",
    ] {
        assert_eq!(
            s.err("resources/read", json!({"uri": bad})),
            -32602,
            "{bad}"
        );
    }
}

#[test]
fn resources_list_answers_and_directory_read_follows_the_declaration() {
    let mut s = Server::start();
    let r = s.ok("resources/list", json!({}));
    assert_eq!(r["resultType"], "complete", "{r}");
    assert!(r["resources"].is_array(), "{r}");
    let d = s.ok("server/discover", json!({}));
    let directory_read = d["capabilities"]["extensions"][EXT]["directoryRead"] == true;
    let r = s.modern(
        "resources/directory/read",
        json!({"uri": "skill://cadai-modeling/references"}),
    );
    assert_eq!(
        r.get("result").is_some(),
        directory_read,
        "resources/directory/read is served only with directoryRead: true: {r}"
    );
}

#[test]
fn legacy_initialize_still_works_next_to_discover() {
    let mut s = Server::start();
    let r = s.raw(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {},
               "clientInfo": {"name": "test", "version": "0"}}),
    );
    assert_eq!(r["result"]["protocolVersion"], "2025-06-18", "{r}");
    let r = s.raw("tools/list", json!({}));
    assert!(r["result"]["tools"].is_array(), "{r}");
}
