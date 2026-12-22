//! T168: slicing over MCP. The server keeps at most five tools (`docs/vision.md`, checked
//! in `mcp.rs`), so the slice is an `export` to a G-code name with a `printer`.
//!
//! Provenance of expected values: the CLI. Every result and error text of the MCP call must
//! equal what `cad slice` prints for the same part, presets and output. Both run a fake
//! slicer (`CADAI_SLICER`, a shell script) that writes the OrcaSlicer 2.5.4 output recorded
//! in `tests/fixtures/orcaslicer` (see the README there).

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

use serde_json::{json, Value};

const PRINTER: &str = "Bambu Lab X1 Carbon 0.4 nozzle";
const PROCESS: &str = "0.20mm Standard @BBL X1C";
const FILAMENT: &str = "Bambu PLA Basic @BBL X1C";
const CUBE: &str = "result = box(20, 20, 20)\n";

struct Server {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    next_id: i64,
}

impl Server {
    /// `cad mcp` with the environment `env`, after `initialize`.
    fn start(env: &[(&str, &Path)]) -> Self {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_cad"));
        cmd.arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit());
        for (k, v) in env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().expect("start cad mcp");
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        let mut s = Server {
            child,
            stdin,
            stdout,
            next_id: 1,
        };
        let r = s.request(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {},
                   "clientInfo": {"name": "test", "version": "0"}}),
        );
        assert!(r.get("result").is_some(), "{r}");
        writeln!(
            s.stdin,
            "{}",
            json!({"jsonrpc": "2.0", "method": "notifications/initialized"})
        )
        .unwrap();
        s
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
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
        assert_eq!(resp["id"], id, "response id: {resp}");
        resp
    }

    /// Calls a tool; returns (isError, text). A JSON-RPC error fails the test.
    fn call(&mut self, tool: &str, args: Value) -> (bool, String) {
        let r = self.request("tools/call", json!({"name": tool, "arguments": args}));
        let result = r
            .get("result")
            .unwrap_or_else(|| panic!("tools/call {tool} must not be an RPC error: {r}"));
        let text = result["content"]
            .as_array()
            .unwrap_or_else(|| panic!("content array: {result}"))
            .iter()
            .filter(|c| c["type"] == "text")
            .map(|c| c["text"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        (result["isError"].as_bool().unwrap_or(false), text)
    }

    fn ok(&mut self, tool: &str, args: Value) -> String {
        let (err, text) = self.call(tool, args);
        assert!(!err, "{tool} must succeed: {text}");
        text
    }

    fn fails(&mut self, tool: &str, args: Value) -> String {
        let (err, text) = self.call(tool, args);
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

fn dir(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("mcp_slice")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn touch(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

/// A fake OrcaSlicer. `FAKE_MODE`: `ok` writes the recorded cube output, `bad` the
/// recorded failure (exit 205), `hang` runs 300 s and then writes `<exe>.ended`.
#[cfg(unix)]
fn fake_slicer(d: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let exe = d.join("fake/orca-slicer");
    let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/orcaslicer");
    let f = f.to_str().unwrap();
    let script = format!(
        r#"#!/bin/sh
out=""; log=""; three=""
while [ $# -gt 0 ]; do
  case "$1" in
    --outputdir) out="$2"; shift 2 ;;
    --logfile) log="$2"; shift 2 ;;
    --export-3mf) three="$2"; shift 2 ;;
    --debug|--datadir|--load-settings|--load-filaments|--slice) shift 2 ;;
    *) shift ;;
  esac
done
case "$FAKE_MODE" in
  ok)
    cp '{f}/cube.log' "$log"
    cp '{f}/cube.statistics.json' "$out/plate_1.statistics.json"
    printf '; fake gcode\n' > "$out/plate_1.gcode"
    if [ -n "$three" ]; then printf 'fake gcode 3mf\n' > "$out/$three"; fi
    exit 0 ;;
  bad)
    cp '{f}/bad.log' "$log"
    cat '{f}/bad.stdout'
    exit 205 ;;
  hang)
    i=0
    while [ $i -lt 300 ]; do sleep 1; i=$((i + 1)); done
    : > "$0.ended"
    exit 0 ;;
esac
exit 3
"#
    );
    touch(&exe, &script);
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    exe
}

/// `cad slice <d>/cube.cad <args>` with the slicer `slicer` in `mode`.
fn cli(d: &Path, slicer: &Path, mode: &str, args: &[&str]) -> Output {
    let part = d.join("cube.cad");
    touch(&part, CUBE);
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("slice")
        .arg(&part)
        .args(args)
        .env("CADAI_SLICER", slicer)
        .env("FAKE_MODE", mode)
        .output()
        .expect("run cad")
}

/// An MCP server with the slicer `slicer` in `mode` and the cube as the current model.
fn server(slicer: &Path, mode: &str) -> Server {
    let mut s = Server::start(&[("CADAI_SLICER", slicer), ("FAKE_MODE", Path::new(mode))]);
    s.ok("eval", json!({"source": CUBE}));
    s
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn export_takes_the_slice_arguments() {
    let mut s = Server::start(&[]);
    let r = s.request("tools/list", json!({}));
    let tools = r["result"]["tools"].as_array().expect("tools array");
    let export = tools.iter().find(|t| t["name"] == "export").unwrap();
    let props = &export["inputSchema"]["properties"];
    assert_eq!(props["printer"]["type"], "string", "{export}");
    assert_eq!(props["process"]["type"], "string", "{export}");
    assert_eq!(props["filaments"]["type"], "array", "{export}");
    assert_eq!(props["filaments"]["items"]["type"], "string", "{export}");
    assert_eq!(props["timeout"]["type"], "number", "{export}");
    let description = export["description"].as_str().unwrap();
    for w in [".gcode.3mf", ".gcode", "printer"] {
        assert!(description.contains(w), "must contain `{w}`: {description}");
    }
}

#[cfg(unix)]
#[test]
fn the_slice_report_equals_the_cli_report() {
    let d = dir("report");
    let exe = fake_slicer(&d);
    let mut s = server(&exe, "ok");
    for name in ["cube.gcode.3mf", "cube.gcode"] {
        let out = d.join(name);
        let out = out.to_str().unwrap();
        let o = cli(
            &d,
            &exe,
            "ok",
            &[
                "--printer",
                PRINTER,
                "--process",
                PROCESS,
                "--filament",
                FILAMENT,
                "--filament",
                FILAMENT,
                "-o",
                out,
            ],
        );
        assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
        let cli_file = std::fs::read(out).unwrap();
        std::fs::remove_file(out).unwrap();
        let text = s.ok(
            "export",
            json!({"path": out, "printer": PRINTER, "process": PROCESS,
                   "filaments": [FILAMENT, FILAMENT]}),
        );
        assert_eq!(text, stdout(&o), "{name}");
        assert_eq!(std::fs::read(out).unwrap(), cli_file, "{name}");
    }
    // The printer alone is enough, as in the CLI.
    let out = d.join("only.gcode");
    let out = out.to_str().unwrap();
    let o = cli(&d, &exe, "ok", &["--printer", PRINTER, "-o", out]);
    assert_eq!(o.status.code(), Some(0), "{}", stderr(&o));
    let text = s.ok("export", json!({"path": out, "printer": PRINTER}));
    assert_eq!(text, stdout(&o));
}

/// A runtime error of the CLI is `cad: <message>`; the MCP tool error is the message.
#[cfg(unix)]
fn same_error(o: &Output, text: &str) {
    assert_eq!(o.status.code(), Some(1), "{}", stderr(o));
    assert_eq!(stderr(o), format!("cad: {text}\n"));
}

#[cfg(unix)]
#[test]
fn a_slicer_failure_is_the_cli_error() {
    let d = dir("bad");
    let exe = fake_slicer(&d);
    let out = d.join("cube.gcode.3mf");
    let out = out.to_str().unwrap();
    let printer = "No Such Printer 0.4 nozzle";
    let o = cli(&d, &exe, "bad", &["--printer", printer, "-o", out]);
    let mut s = server(&exe, "bad");
    let text = s.fails("export", json!({"path": out, "printer": printer}));
    same_error(&o, &text);
    assert!(text.contains("205"), "{text}");
    assert!(!Path::new(out).exists());
}

#[cfg(unix)]
#[test]
fn a_hanging_slicer_stops_at_the_timeout_and_the_server_goes_on() {
    let d = dir("hang");
    let exe = fake_slicer(&d);
    let out = d.join("cube.gcode.3mf");
    let out = out.to_str().unwrap();
    let o = cli(
        &d,
        &exe,
        "hang",
        &["--printer", PRINTER, "-o", out, "--timeout", "1"],
    );
    let mut s = server(&exe, "hang");
    let text = s.fails(
        "export",
        json!({"path": out, "printer": PRINTER, "timeout": 1}),
    );
    assert!(
        !d.join("fake/orca-slicer.ended").exists(),
        "the slicer ran to its end before the server answered: {text}"
    );
    same_error(&o, &text);
    assert!(text.contains("did not finish"), "{text}");
    // box(10, 10, 10): volume 1000 (analytic).
    let text = s.ok("eval", json!({"source": "result = box(10, 10, 10)"}));
    assert!(text.contains("1000"), "{text}");
}

#[test]
fn a_missing_slicer_is_the_cli_error() {
    let d = dir("missing");
    let missing = d.join("no-slicer");
    let out = d.join("cube.gcode.3mf");
    let out = out.to_str().unwrap();
    let o = cli(&d, &missing, "ok", &["--printer", PRINTER, "-o", out]);
    let mut s = server(&missing, "ok");
    let text = s.fails("export", json!({"path": out, "printer": PRINTER}));
    assert_eq!(o.status.code(), Some(1), "{}", stderr(&o));
    assert_eq!(stderr(&o), format!("cad: {text}\n"));
    assert!(text.contains("CADAI_SLICER"), "{text}");
}

#[test]
fn a_bad_output_name_is_the_cli_error() {
    let d = dir("bad_name");
    let missing = d.join("no-slicer");
    let out = d.join("cube.3mf");
    let out = out.to_str().unwrap();
    // The CLI shows it as a usage error: `cad: <message>.` and the usage text.
    let o = cli(&d, &missing, "ok", &["--printer", PRINTER, "-o", out]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    let mut s = server(&missing, "ok");
    let text = s.fails("export", json!({"path": out, "printer": PRINTER}));
    assert!(
        stderr(&o).starts_with(&format!("cad: {text}.\n")),
        "MCP: {text}\nCLI: {}",
        stderr(&o)
    );
    assert!(text.contains(".gcode.3mf"), "{text}");
    assert!(!Path::new(out).exists());
}

#[test]
fn incomplete_slice_arguments_are_tool_errors() {
    let d = dir("incomplete");
    let missing = d.join("no-slicer");
    let gcode = d.join("cube.gcode");
    let gcode = gcode.to_str().unwrap();
    let mut s = Server::start(&[("CADAI_SLICER", &missing)]);
    let text = s.fails("export", json!({"path": gcode, "printer": PRINTER}));
    assert!(text.contains("eval"), "no model: {text}");
    s.ok("eval", json!({"source": CUBE}));
    let text = s.fails("export", json!({"path": gcode}));
    assert!(text.contains("printer"), "{text}");
    let text = s.fails("export", json!({"printer": PRINTER}));
    assert!(text.contains("path"), "{text}");
    // Review check: slice presets without `printer` are not silently dropped by a normal
    // export.
    let three = d.join("cube.3mf");
    for extra in [
        json!({"process": PROCESS}),
        json!({"filaments": [FILAMENT]}),
    ] {
        let mut args = extra.clone();
        args["path"] = json!(three.to_str().unwrap());
        let text = s.fails("export", args);
        assert!(text.contains("printer"), "{extra}: {text}");
        assert!(!three.exists(), "{extra}: wrote {}", three.display());
    }
    for bad in [json!("x"), json!([1]), json!({"a": "b"})] {
        let r = s.request(
            "tools/call",
            json!({"name": "export", "arguments":
                   {"path": gcode, "printer": PRINTER, "filaments": bad}}),
        );
        assert_eq!(r["error"]["code"], -32602, "{r}");
    }
}
