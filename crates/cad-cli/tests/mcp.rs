//! T025: the stdio MCP server (`cad mcp`), driven over JSON-RPC 2.0, one message per line.
//!
//! Provenance of expected values: analytic. box(10, 20, 30): volume 6000;
//! box(10, 10, 10): volume 1000. The language reference is the file `grammar/cad.ebnf`.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use base64::Engine;
use serde_json::{json, Value};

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

    fn send_line(&mut self, line: &str) {
        writeln!(self.stdin, "{line}").unwrap();
        self.stdin.flush().unwrap();
    }

    fn read(&mut self) -> Value {
        let mut line = String::new();
        let n = self.stdout.read_line(&mut line).unwrap();
        assert!(n > 0, "server closed stdout");
        serde_json::from_str(&line).unwrap_or_else(|e| panic!("bad JSON `{line}`: {e}"))
    }

    /// Sends a request and returns the whole response; checks `jsonrpc` and `id`.
    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        self.send_line(&msg.to_string());
        let resp = self.read();
        assert_eq!(resp["jsonrpc"], "2.0", "{resp}");
        assert_eq!(resp["id"], id, "response id: {resp}");
        resp
    }

    fn notify(&mut self, method: &str) {
        let msg = json!({"jsonrpc": "2.0", "method": method});
        self.send_line(&msg.to_string());
    }

    fn initialized() -> Self {
        let mut s = Server::start();
        let r = s.request(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {},
                   "clientInfo": {"name": "test", "version": "0"}}),
        );
        assert!(r.get("result").is_some(), "{r}");
        s.notify("notifications/initialized");
        s
    }

    /// Calls a tool; returns (isError, text of all text content).
    fn call(&mut self, tool: &str, args: Value) -> (bool, String, Value) {
        let r = self.request("tools/call", json!({"name": tool, "arguments": args}));
        let result = r
            .get("result")
            .unwrap_or_else(|| panic!("tools/call {tool}: no result: {r}"))
            .clone();
        let is_error = result["isError"].as_bool().unwrap_or(false);
        let text: String = result["content"]
            .as_array()
            .unwrap_or_else(|| panic!("content array: {result}"))
            .iter()
            .filter(|c| c["type"] == "text")
            .map(|c| c["text"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        (is_error, text, result)
    }

    fn ok(&mut self, tool: &str, args: Value) -> String {
        let (err, text, _) = self.call(tool, args);
        assert!(!err, "{tool} must succeed: {text}");
        text
    }

    fn fails(&mut self, tool: &str, args: Value) -> String {
        let (err, text, _) = self.call(tool, args);
        assert!(err, "{tool} must fail with isError: {text}");
        text
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn contains(text: &str, words: &[&str]) {
    for w in words {
        assert!(text.contains(w), "must contain `{w}`:\n{text}");
    }
}

fn out_dir(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mcp")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn initialize_reports_tools_capability() {
    let mut s = Server::start();
    let r = s.request(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {},
               "clientInfo": {"name": "test", "version": "0"}}),
    );
    let res = &r["result"];
    assert_eq!(res["protocolVersion"], "2025-06-18", "{r}");
    assert!(res["capabilities"]["tools"].is_object(), "{r}");
    assert!(res["serverInfo"]["name"].is_string(), "{r}");
    assert!(res["serverInfo"]["version"].is_string(), "{r}");
}

#[test]
fn tools_list_has_at_most_five_tools() {
    let mut s = Server::initialized();
    let r = s.request("tools/list", json!({}));
    let tools = r["result"]["tools"].as_array().expect("tools array");
    assert!(tools.len() <= 5, "at most 5 tools, got {}", tools.len());
    let names: Vec<&str> = tools.iter().map(|t| t["name"].as_str().unwrap()).collect();
    for n in ["eval", "history", "inspect", "export", "spec"] {
        assert!(names.contains(&n), "tool `{n}` in {names:?}");
    }
    for t in tools {
        assert!(t["description"].is_string(), "{t}");
        assert_eq!(t["inputSchema"]["type"], "object", "{t}");
    }
}

#[test]
fn eval_failing_eval_keeps_state_and_undo() {
    let mut s = Server::initialized();
    let text = s.ok("eval", json!({"source": "result = box(10, 20, 30)"}));
    contains(&text, &["valid", "volume 6000"]);

    let text = s.fails(
        "eval",
        json!({"source": "a = box(1, 2, 3)\nb = boxx(1, 2, 3)"}),
    );
    contains(&text, &["line 2, col 5", "boxx", "Hint:"]);

    // The failing eval committed nothing: the next eval compares against the first box.
    let text = s.ok("eval", json!({"source": "result = box(10, 10, 10)"}));
    contains(&text, &["volume 1000 (was 6000)"]);

    let text = s.ok("history", json!({"action": "undo"}));
    contains(&text, &["volume 6000 (was 1000)"]);

    let text = s.fails("history", json!({"action": "undo"}));
    contains(&text, &["nothing to undo"]);
}

#[test]
fn checkpoint_and_restore() {
    let mut s = Server::initialized();
    s.ok("eval", json!({"source": "result = box(10, 20, 30)"}));
    s.ok("history", json!({"action": "checkpoint", "name": "base"}));
    s.ok("eval", json!({"source": "result = box(10, 10, 10)"}));
    let text = s.ok("history", json!({"action": "restore", "name": "base"}));
    contains(&text, &["volume 6000 (was 1000)"]);
    let text = s.fails("history", json!({"action": "restore", "name": "nope"}));
    contains(&text, &["nope", "base"]);
    let text = s.fails("history", json!({"action": "rewind"}));
    contains(&text, &["rewind", "undo", "checkpoint", "restore"]);
    let text = s.fails("history", json!({"action": "checkpoint"}));
    contains(&text, &["name"]);
}

#[test]
fn inspect_lists_tagged_faces() {
    let mut s = Server::initialized();
    let text = s.fails("inspect", json!({}));
    contains(&text, &["eval"]);
    s.ok(
        "eval",
        json!({"source": "plate = box(40, 20, 5)\nhole = cylinder(3, 5).translate([20, 10, 0])\nresult = plate - hole"}),
    );
    let text = s.ok("inspect", json!({}));
    assert!(text.lines().any(|l| l.starts_with("faces 7")), "{text}");
    assert!(
        text.lines()
            .any(|l| l.contains("cylinder") && l.contains("tags=hole") && l.contains("r=3")),
        "{text}"
    );
    // Another part by name: the plate before the cut is a plain box.
    let text = s.ok("inspect", json!({"part": "plate"}));
    assert!(text.lines().any(|l| l.starts_with("faces 6")), "{text}");
    let text = s.fails("inspect", json!({"part": "nope"}));
    contains(&text, &["nope", "plate", "hole", "result"]);
}

/// T302: `inspect` with `part` lists a tool of separate solids (a disjoint union, a cut
/// that splits) like `cad inspect --part`. Provenance: 2 triangular prisms of 5 faces each;
/// the plate cut in two: 2 boxes of 6 faces.
#[test]
fn inspect_part_lists_a_tool_of_separate_solids() {
    let mut s = Server::initialized();
    s.ok(
        "eval",
        json!({"source": "plate = box(54.8, 30.8, 2).move(-27.4, -15.4, 25)\n\
            bead = polygon([[13.2, 21], [13.7, 22], [13.2, 22]], plane=YZ).extrude(10).move(-5, 0, 0)\n\
            beads = bead + bead.mirror(XZ)\n\
            cut = plate - box(2, 40, 2).move(-1, -20, 25)\n\
            result = plate + beads.move(0, 0, 4)\n"}),
    );
    let text = s.ok("inspect", json!({"part": "beads"}));
    assert!(text.lines().any(|l| l == "faces 10"), "{text}");
    let text = s.ok("inspect", json!({"part": "cut"}));
    assert!(text.lines().any(|l| l == "faces 12"), "{text}");
}

#[test]
fn export_writes_files_and_returns_inline_preview() {
    let d = out_dir("export");
    let mut s = Server::initialized();
    let text = s.fails(
        "export",
        json!({"path": d.join("x.step").to_str().unwrap()}),
    );
    contains(&text, &["eval"]);
    s.ok("eval", json!({"source": "result = box(10, 20, 30)"}));

    let step = d.join("box.step");
    s.ok("export", json!({"path": step.to_str().unwrap()}));
    assert!(std::fs::read_to_string(&step)
        .unwrap()
        .starts_with("ISO-10303-21"));

    let text = s.fails(
        "export",
        json!({"path": d.join("box.obj").to_str().unwrap()}),
    );
    contains(&text, &[".obj", "step", "stl", "3mf", "glb", "png"]);
    assert!(!d.join("box.obj").exists());

    let (err, _, result) = s.call("export", json!({"view": "iso"}));
    assert!(!err, "{result}");
    let image = result["content"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["type"] == "image")
        .unwrap_or_else(|| panic!("image content: {result}"))
        .clone();
    assert_eq!(image["mimeType"], "image/png");
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(image["data"].as_str().unwrap())
        .unwrap();
    assert_eq!(&bytes[0..8], b"\x89PNG\r\n\x1a\n", "PNG signature");

    let text = s.fails("export", json!({"view": "bottom"}));
    contains(&text, &["bottom", "front", "top", "right", "iso", "sheet"]);
}

/// T161: the export tool writes 3MF from a `.3mf` path and its description names the format.
#[test]
fn export_writes_3mf() {
    let d = out_dir("export_3mf");
    let mut s = Server::initialized();
    let tools = s.request("tools/list", json!({}));
    let desc = tools["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "export")
        .unwrap()["description"]
        .as_str()
        .unwrap()
        .to_string();
    contains(&desc, &[".3mf"]);
    s.ok("eval", json!({"source": "result = box(10, 20, 30)"}));
    let path = d.join("box.3mf");
    let text = s.ok("export", json!({"path": path.to_str().unwrap()}));
    contains(&text, &["wrote"]);
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(
        &bytes[0..4],
        b"PK\x03\x04",
        "ZIP local file header signature"
    );
}

/// T143: a STEP export re-reads the file and says so; `step_check: false` skips that.
#[test]
fn export_step_reports_the_round_trip_check() {
    let d = out_dir("export_step_check");
    let mut s = Server::initialized();
    s.ok("eval", json!({"source": "result = box(10, 20, 30)"}));
    let step = d.join("box.step");
    let text = s.ok("export", json!({"path": step.to_str().unwrap()}));
    contains(&text, &["re-read"]);
    let text = s.ok(
        "export",
        json!({"path": step.to_str().unwrap(), "step_check": false}),
    );
    contains(&text, &["skipped"]);
    assert!(!text.contains("re-read"), "{text}");
    let r = s.request(
        "tools/call",
        json!({"name": "export",
               "arguments": {"path": step.to_str().unwrap(), "step_check": "no"}}),
    );
    assert_eq!(r["error"]["code"], -32602, "{r}");
    let msg = r["error"]["message"].as_str().unwrap();
    contains(msg, &["step_check", "boolean"]);
}

#[test]
fn spec_returns_the_language_reference() {
    let mut s = Server::initialized();
    let text = s.ok("spec", json!({}));
    let grammar = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../grammar/cad.ebnf"),
    )
    .unwrap();
    assert!(
        text.contains(&grammar),
        "spec must contain grammar/cad.ebnf"
    );
}

/// T131: `spec` with `topic` serves the same section as `cad spec <topic>`.
#[test]
fn spec_topic_matches_the_cli() {
    let mut s = Server::initialized();
    for topic in ["sweep", "fillet"] {
        let text = s.ok("spec", json!({"topic": topic}));
        let cli = Command::new(env!("CARGO_BIN_EXE_cad"))
            .args(["spec", topic])
            .output()
            .unwrap();
        assert!(cli.status.success(), "cad spec {topic}");
        assert!(
            text.as_bytes() == cli.stdout,
            "spec topic={topic} differs from the CLI:\n{text}"
        );
    }
    let text = s.fails("spec", json!({"topic": "nosuchtopic"}));
    contains(&text, &["nosuchtopic", "selectors", "sweep"]);
}

/// T173: `topic` takes one function, a list of topics, or a space-separated string; the text
/// equals `cad spec` with the same topics.
#[test]
fn spec_topics_match_the_cli() {
    let mut s = Server::initialized();
    let cli = |topics: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_cad"))
            .arg("spec")
            .args(topics)
            .output()
            .unwrap();
        assert!(o.status.success(), "cad spec {topics:?}");
        String::from_utf8(o.stdout).unwrap()
    };
    let one = s.ok("spec", json!({"topic": "polyline"}));
    assert_eq!(one, cli(&["polyline"]));
    assert!(one.contains("more: cad spec profiles"), "{one}");
    let two = cli(&["polyline", "sweep"]);
    assert_eq!(s.ok("spec", json!({"topic": ["polyline", "sweep"]})), two);
    assert_eq!(s.ok("spec", json!({"topic": "polyline sweep"})), two);
    let text = s.fails("spec", json!({"topic": ["polyline", "nosuch"]}));
    contains(&text, &["no reference topic `nosuch`"]);
}

/// T260: boolean aliases and `math` give the same text as the CLI.
#[test]
fn spec_aliases_match_the_cli() {
    let mut s = Server::initialized();
    let cli = |topics: &[&str]| {
        let o = Command::new(env!("CARGO_BIN_EXE_cad"))
            .arg("spec")
            .args(topics)
            .output()
            .unwrap();
        assert!(o.status.success(), "cad spec {topics:?}");
        String::from_utf8(o.stdout).unwrap()
    };
    for topic in ["intersect", "cut", "math"] {
        assert_eq!(
            s.ok("spec", json!({"topic": topic})),
            cli(&[topic]),
            "{topic}"
        );
    }
    assert_eq!(
        s.ok(
            "spec",
            json!({"topic": ["revolve", "intersect", "extrude"]})
        ),
        cli(&["revolve", "intersect", "extrude"])
    );
}

/// Review check: a `topic` of a wrong type is a protocol error that names both accepted forms.
#[test]
fn review_spec_topic_type_error_names_the_list_form() {
    let mut s = Server::initialized();
    let r = s.request(
        "tools/call",
        json!({"name": "spec", "arguments": {"topic": 5}}),
    );
    assert_eq!(r["error"]["code"], -32602, "{r}");
    let msg = r["error"]["message"].as_str().unwrap_or("");
    contains(msg, &["topic", "string", "list"]);
}

/// Review check: `topic` together with `skill` is not dropped in silence.
#[test]
fn review_spec_topic_with_skill_is_not_ignored() {
    let mut s = Server::initialized();
    let skill = s.ok("spec", json!({"skill": "cadai-modeling"}));
    let (_, text, _) = s.call(
        "spec",
        json!({"skill": "cadai-modeling", "topic": "fillet"}),
    );
    assert!(
        text != skill,
        "topic=fillet with skill returned SKILL.md unchanged"
    );
}

#[test]
fn protocol_errors_keep_the_server_running() {
    let mut s = Server::initialized();
    let r = s.request("frobnicate", json!({}));
    assert_eq!(r["error"]["code"], -32601, "{r}");

    let r = s.request("tools/call", json!({"name": "nope", "arguments": {}}));
    assert_eq!(r["error"]["code"], -32602, "{r}");
    assert!(
        r["error"]["message"].as_str().unwrap().contains("nope"),
        "{r}"
    );

    let r = s.request("tools/call", json!({"name": "eval", "arguments": {}}));
    assert_eq!(r["error"]["code"], -32602, "missing source: {r}");
    assert!(
        r["error"]["message"].as_str().unwrap().contains("source"),
        "{r}"
    );

    s.send_line("{not json");
    let r = s.read();
    assert_eq!(r["error"]["code"], -32700, "{r}");
    assert!(r["id"].is_null(), "{r}");

    let r = s.request("ping", json!({}));
    assert!(r["result"].is_object(), "{r}");
}

#[test]
fn review_invalid_requests() {
    let mut s = Server::initialized();
    // JSON-RPC 2.0 section 5: invalid request. A trailing ping bounds the read.
    for line in [
        r#"{"jsonrpc":"2.0","id":1,"method":42}"#,
        r#"{"jsonrpc":"1.0","id":2,"method":"ping"}"#,
    ] {
        s.send_line(line);
    }
    s.send_line(r#"{"jsonrpc":"2.0","id":3,"method":"ping"}"#);
    for id in [1, 2] {
        let r = s.read();
        assert_eq!(r["error"]["code"], -32600, "{r}");
        assert_eq!(r["id"], id);
    }
    assert_eq!(s.read()["id"], 3);
}

#[test]
fn review_arguments_must_be_an_object() {
    let mut s = Server::initialized();
    // MCP CallToolRequest specifies an object for arguments.
    let r = s.request("tools/call", json!({"name":"inspect","arguments":[]}));
    assert_eq!(r["error"]["code"], -32602, "{r}");
}

/// T050: skill directories of `skills/` and their files (relative, `/`-separated).
fn skill_tree() -> Vec<(String, Vec<String>)> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(base, &p, out);
            } else {
                let parts: Vec<String> = p
                    .strip_prefix(base)
                    .unwrap()
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect();
                out.push(parts.join("/"));
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    let mut tree = Vec::new();
    for e in std::fs::read_dir(&root).expect("skills/ exists") {
        let dir = e.unwrap().path();
        if dir.is_dir() {
            let mut files = Vec::new();
            walk(&dir, &dir, &mut files);
            files.sort();
            tree.push((
                dir.file_name().unwrap().to_string_lossy().into_owned(),
                files,
            ));
        }
    }
    tree.sort();
    tree
}

#[test]
fn skills_through_spec_are_byte_identical_to_cli_and_files() {
    let tree = skill_tree();
    assert!(
        tree.iter().any(|(n, _)| n == "cadai-modeling"),
        "skills/cadai-modeling exists"
    );
    let mut s = Server::initialized();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills");
    for (name, files) in &tree {
        let main = s.ok("spec", json!({"skill": name}));
        let disk = std::fs::read_to_string(root.join(name).join("SKILL.md")).unwrap();
        assert!(main == disk, "spec skill={name} differs from SKILL.md");
        for file in files {
            let text = s.ok("spec", json!({"skill": name, "file": file}));
            let disk = std::fs::read(root.join(name).join(file)).unwrap();
            assert!(
                text.as_bytes() == disk,
                "spec {name}/{file} differs from the file"
            );
            let cli = Command::new(env!("CARGO_BIN_EXE_cad"))
                .args(["skills", "show", name, file])
                .output()
                .unwrap();
            assert!(cli.status.success(), "cad skills show {name} {file}");
            assert!(cli.stdout == disk, "CLI {name}/{file} differs from MCP");
        }
    }
}

#[test]
fn skills_are_discoverable_without_the_extension() {
    let mut s = Server::start();
    let r = s.request(
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {},
               "clientInfo": {"name": "test", "version": "0"}}),
    );
    let instructions = r["result"]["instructions"].as_str().expect("instructions");
    for (name, _) in skill_tree() {
        assert!(
            instructions.contains(&name),
            "instructions list skill `{name}`: {instructions}"
        );
    }
    s.notify("notifications/initialized");
    let r = s.request("tools/list", json!({}));
    let spec = r["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "spec")
        .unwrap()
        .clone();
    assert_eq!(
        spec["inputSchema"]["properties"]["skill"]["type"], "string",
        "{spec}"
    );
    assert_eq!(
        spec["inputSchema"]["properties"]["file"]["type"], "string",
        "{spec}"
    );

    let text = s.fails("spec", json!({"skill": "nope"}));
    contains(&text, &["nope", "cadai-modeling", "cadai-from-drawing"]);
    let text = s.fails(
        "spec",
        json!({"skill": "cadai-modeling", "file": "../x.md"}),
    );
    contains(&text, &["../x.md", "SKILL.md"]);
    let text = s.fails("spec", json!({"file": "SKILL.md"}));
    contains(&text, &["skill"]);
    let r = s.request(
        "tools/call",
        json!({"name": "spec", "arguments": {"skill": 3}}),
    );
    assert_eq!(r["error"]["code"], -32602, "{r}");
}

/// T138: `eval` takes a `timeout` in seconds, the time window of the evaluation.
#[test]
fn eval_timeout_sets_the_time_limit() {
    let mut s = Server::initialized();
    let r = s.request("tools/list", json!({}));
    let tools = r["result"]["tools"].as_array().unwrap();
    let eval = tools.iter().find(|t| t["name"] == "eval").unwrap();
    assert_eq!(
        eval["inputSchema"]["properties"]["timeout"]["type"], "number",
        "{eval}"
    );

    // Line 3 runs the first long operation (a difference); a window of 1 µs is spent by then.
    let src =
        "plate = box(40, 20, 5)\nhole = cylinder(3, 5).move(20, 10, 0)\nresult = plate - hole\n";
    let text = s.fails("eval", json!({"source": src, "timeout": 0.000001}));
    contains(&text, &["line 3", "`difference`", "did not finish"]);
    let text = s.ok("eval", json!({"source": src, "timeout": 3600}));
    contains(&text, &["volume"]);

    for bad in [json!(-1), json!(0), json!("ten")] {
        let r = s.request(
            "tools/call",
            json!({"name": "eval", "arguments": {"source": src, "timeout": bad}}),
        );
        assert_eq!(r["error"]["code"], -32602, "timeout {bad}: {r}");
        assert!(
            r["error"]["message"].as_str().unwrap().contains("timeout"),
            "{r}"
        );
    }
}

#[test]
fn end_of_input_stops_the_server() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    writeln!(stdin, r#"{{"jsonrpc":"2.0","id":1,"method":"ping"}}"#).unwrap();
    drop(stdin);
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let r: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(r["id"], 1, "{r}");
    let status = child.wait().unwrap();
    assert_eq!(status.code(), Some(0), "EOF exits 0");
}
