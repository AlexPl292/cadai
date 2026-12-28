//! T293 acceptance checks: a Python list comprehension (`[... for ...]`) or a `for`
//! statement is an error that says cad has no list comprehensions or loops and names what to
//! write instead (`pattern_linear` / `pattern_polar`, an explicit list), not "Add the missing
//! `]`". Same text through `cad eval` and the MCP `eval` tool.
//!
//! Provenance: the positions are counted with awk (`index($0, "for")` on line 2 gives 51 for
//! C1 and 39 for C2; the `for` statement starts at line 1 col 1). The unchanged text for a
//! list that is really missing its `]` is the output of the release `cad eval` at base
//! 96c6eba (a regression guard: it asserts only what the base did).

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

use cad_lang::{parse, LangError};
use serde_json::{json, Value};

const C1: &str = "hc = [[0, 0], [10, 0]]\n\
     holes = group([cylinder(1, 5).move(p[0], p[1], 0) for p in hc])\n\
     result = holes\n";

const C2: &str = "xs = [0, 10]\n\
     holes = [cylinder(1, 5).move(x, 0, 0) for x in xs]\n\
     result = box(1, 1, 1)\n";

const LOOP: &str = "for x in [0, 10]:\n    b = box(1, 1, 1)\nresult = box(1, 1, 1)\n";

/// A list that is really missing its `]`.
const MISSING: &str = "p = [1, 2\nresult = box(1, 1, 1)\n";
const MISSING_ERROR: &str = "line 2, col 1: expected `]` to close the vector `[`, found name \
     `result`. Hint: Add the missing `]`.";

fn parse_err(src: &str) -> LangError {
    match parse(src) {
        Ok(_) => panic!("expected a parse error for {src:?}"),
        Err(e) => e,
    }
}

/// The text names the alternatives and does not ask for a `]`.
fn assert_names_alternatives(text: &str) {
    for want in ["pattern_linear", "pattern_polar", "explicit list"] {
        assert!(text.contains(want), "does not name {want}: {text:?}");
    }
    assert!(
        !text.contains("Add the missing `]`"),
        "still asks for a `]`: {text:?}"
    );
}

fn assert_comprehension_error(e: &LangError, line: usize, col: usize) {
    let text = e.to_string();
    assert_eq!((e.line, e.col), (line, col), "wrong position: {text}");
    let lower = text.to_lowercase();
    assert!(
        lower.contains("no list comprehension") && lower.contains("loop"),
        "does not say cad has no list comprehensions or loops: {text:?}"
    );
    assert_names_alternatives(&text);
}

fn assert_loop_error(e: &LangError) {
    let text = e.to_string();
    assert_eq!((e.line, e.col), (1, 1), "wrong position: {text}");
    assert!(
        text.to_lowercase().contains("no loops"),
        "does not say cad has no loops: {text:?}"
    );
    assert_names_alternatives(&text);
}

#[test]
fn comprehension_inside_a_call_is_an_error_at_for() {
    assert_comprehension_error(&parse_err(C1), 2, 51);
}

#[test]
fn comprehension_as_a_value_is_an_error_at_for() {
    assert_comprehension_error(&parse_err(C2), 2, 39);
}

#[test]
fn for_statement_says_cad_has_no_loops() {
    assert_loop_error(&parse_err(LOOP));
}

#[test]
fn missing_bracket_keeps_its_error() {
    assert_eq!(parse_err(MISSING).to_string(), MISSING_ERROR);
}

fn write(name: &str, src: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("no_loops_error");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, src).unwrap();
    file
}

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

/// Review check: the hint offers only function names that exist. `pattern_polar` is not one
/// (`cad spec patterns` lists `pattern_circular`, `circular_pattern`, `polar_pattern`), so
/// the hint must not offer it as a call or an alias; every name it does offer must run.
#[test]
fn hint_offers_only_functions_that_exist() {
    let text = parse_err(C1).to_string();
    assert!(
        !text.contains("`pattern_polar(") && !text.contains("alias `pattern_polar`"),
        "offers the unknown `pattern_polar`: {text:?}"
    );
    for name in ["pattern_linear", "pattern_circular", "polar_pattern"] {
        if !text.contains(&format!("`{name}")) {
            continue;
        }
        let src = if name == "pattern_linear" {
            format!("a = box(1, 1, 1)\nresult = {name}(a, [1, 0, 0], 2, 5)\n")
        } else {
            format!("a = box(1, 1, 1).move(5, 0, 0)\nresult = {name}(a, 4)\n")
        };
        if let Err(e) = cad_lang::eval(&cad_kernel::OcctKernel, &src) {
            panic!("the hint names `{name}`, which fails: {e}");
        }
    }
}

#[test]
fn cli_eval_prints_the_same_errors() {
    for (name, src) in [("c1.cad", C1), ("c2.cad", C2), ("loop.cad", LOOP)] {
        let file = write(name, src);
        let f = file.to_str().unwrap();
        let o = cad(&["eval", f]);
        assert!(!o.status.success(), "{name} must fail");
        assert_eq!(
            String::from_utf8_lossy(&o.stderr),
            format!("cad: {f}: {}\n", parse_err(src)),
            "{name}"
        );
        assert_names_alternatives(&String::from_utf8_lossy(&o.stderr));
    }
    let file = write("missing.cad", MISSING);
    let f = file.to_str().unwrap();
    let o = cad(&["eval", f]);
    assert!(!o.status.success());
    assert_eq!(
        String::from_utf8_lossy(&o.stderr),
        format!("cad: {f}: {MISSING_ERROR}\n")
    );
    assert_eq!(String::from_utf8_lossy(&o.stdout), "");
}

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
        let note = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        writeln!(s.stdin, "{note}").unwrap();
        s.stdin.flush().unwrap();
        s
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.stdin, "{msg}").unwrap();
        self.stdin.flush().unwrap();
        let mut line = String::new();
        assert!(
            self.stdout.read_line(&mut line).unwrap() > 0,
            "server closed"
        );
        let resp: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(resp["id"], id, "{resp}");
        resp
    }

    /// Calls the `eval` tool; returns (isError, text).
    fn eval(&mut self, src: &str) -> (bool, String) {
        let r = self.request(
            "tools/call",
            json!({"name": "eval", "arguments": {"source": src}}),
        );
        let result = &r["result"];
        let text = result["content"]
            .as_array()
            .unwrap_or_else(|| panic!("content: {r}"))
            .iter()
            .filter(|c| c["type"] == "text")
            .map(|c| c["text"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
            .join("\n");
        (result["isError"].as_bool().unwrap_or(false), text)
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn mcp_eval_gives_the_same_text() {
    let mut s = Server::start();
    for src in [C1, C2, LOOP] {
        let (is_error, text) = s.eval(src);
        assert!(is_error, "must fail: {text}");
        assert_eq!(text, parse_err(src).to_string());
        assert_names_alternatives(&text);
    }
    let (is_error, text) = s.eval(MISSING);
    assert!(is_error);
    assert_eq!(text, MISSING_ERROR);
}
