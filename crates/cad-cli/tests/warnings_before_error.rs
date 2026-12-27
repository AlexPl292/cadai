//! T290 acceptance checks: when a program fails, the warnings that statements before the
//! failure raised are printed after the error (`cad eval` and the MCP `eval` tool), each
//! once. A failure with no warning prints the same text as before.
//!
//! Reproducer G (ModelMania 2018 P2, bench run 2026-12-27-0936, reduced): the circle r 5
//! at (0, 5) is tangent to the polygon's bottom edge, so `u` is 3 regions, two of which meet
//! at (0, 0) (T288 warns at its `-`, line 1 col 51). The fillet on line 3 (`fillet` at col
//! 7) fails at the tangent contacts.
//!
//! Provenance: the positions are counted with awk (`index($0, " - ") + 1` gives 51 on line 1
//! of G and 52 on line 1 of S; `index($0, "fillet")` gives 7 on line 3 of G). The error text
//! of each failure is the library's own error for the same program (`cad_lang::eval`), so
//! "the same error as today" is a comparison with the unchanged error path, not a stored
//! value.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

use cad_kernel::OcctKernel;
use serde_json::{json, Value};

const G: &str = "u = polygon([[-4, 0], [4, 0], [4, 20], [-4, 20]]) - circle(5, at=[0, 5])\n\
     p = u.extrude(10)\n\
     b = p.fillet(p.edges(), 50)\n\
     result = b\n";

/// The profile difference and the failing fillet in one statement: the failing statement
/// itself raises the warning.
const S: &str = "b = (polygon([[-4, 0], [4, 0], [4, 20], [-4, 20]]) - circle(5, at=[0, 5]))\
     .extrude(10).edges().fillet(50)\n\
     result = b\n";

/// A failing fillet after statements that raise no warning (a part `p` exists before it).
const N: &str = "p = box(10, 10, 10)\n\
     b = p.fillet(p.edges(), 50)\n\
     result = b\n";

/// A failing first statement: no part exists before it, no warning.
const N1: &str = "result = box(10, 10, 10).fillet(box(10, 10, 10).edges(), 50)\n";

const G_WARNING: &str =
    "warning: line 1, col 51: the `-` of two profiles in `u` leaves 3 regions; 2 of them \
     meet only at the point (0, 0)";

const S_WARNING: &str =
    "warning: line 1, col 52: the `-` of two profiles in `b` leaves 3 regions; 2 of them \
     meet only at the point (0, 0)";

fn write(name: &str, src: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("warnings_before_error");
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

/// The library's error text for `src`, which must fail.
fn lib_error(src: &str) -> String {
    match cad_lang::eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e.to_string(),
    }
}

/// Number of lines of `text` that are point-contact warnings.
fn meet_warnings(text: &str) -> usize {
    text.lines()
        .filter(|l| l.starts_with("warning:") && l.contains("meet only at the point"))
        .count()
}

#[test]
fn g_eval_prints_the_error_then_the_warning() {
    let file = write("g.cad", G);
    let f = file.to_str().unwrap();
    let o = cad(&["eval", f]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(!o.status.success(), "must fail: {err}");
    let e = lib_error(G);
    assert!(
        e.starts_with("line 3, col 7: `fillet` in `b` failed"),
        "the error of G: {e}"
    );
    let first = format!("cad: {f}: {e}\n");
    assert!(err.starts_with(&first), "error first, as today:\n{err}");
    let w = err
        .find(&format!("\n{G_WARNING}"))
        .unwrap_or_else(|| panic!("no line-1 warning:\n{err}"));
    assert!(
        w >= first.len() - 1,
        "the warning comes after the error:\n{err}"
    );
    assert_eq!(meet_warnings(&err), 1, "printed once:\n{err}");
    assert_eq!(
        String::from_utf8_lossy(&o.stdout),
        "",
        "nothing on stdout for a failure"
    );
}

#[test]
fn a_warning_of_the_failing_statement_is_printed_once() {
    let file = write("s.cad", S);
    let f = file.to_str().unwrap();
    let o = cad(&["eval", f]);
    let err = String::from_utf8_lossy(&o.stderr).to_string();
    assert!(!o.status.success(), "must fail: {err}");
    assert!(
        err.starts_with(&format!("cad: {f}: {}\n", lib_error(S))),
        "error first:\n{err}"
    );
    assert!(err.contains(&format!("\n{S_WARNING}")), "warning:\n{err}");
    assert_eq!(meet_warnings(&err), 1, "printed once:\n{err}");
}

#[test]
fn failures_without_warnings_print_the_same_text() {
    let file = write("n.cad", N);
    let f = file.to_str().unwrap();
    let o = cad(&["eval", f]);
    assert!(!o.status.success());
    assert_eq!(
        String::from_utf8_lossy(&o.stderr),
        format!(
            "cad: {f}: {}\ninspect: cad inspect {f} --part p\n",
            lib_error(N)
        )
    );
    assert_eq!(String::from_utf8_lossy(&o.stdout), "");

    let file = write("n1.cad", N1);
    let f = file.to_str().unwrap();
    let o = cad(&["eval", f]);
    assert!(!o.status.success());
    assert_eq!(
        String::from_utf8_lossy(&o.stderr),
        format!("cad: {f}: {}\n", lib_error(N1))
    );
    assert_eq!(String::from_utf8_lossy(&o.stdout), "");
}

#[test]
fn eval_part_that_succeeds_is_unchanged() {
    let file = write("g_part.cad", G);
    let f = file.to_str().unwrap();
    let o = cad(&["eval", f, "--part", "p"]);
    let out = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(
        o.status.success(),
        "{out}{}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(out.starts_with("part `p`: valid"), "{out}");
    assert!(out.contains(&format!("\n{G_WARNING}")), "{out}");
    assert_eq!(meet_warnings(&out), 1, "{out}");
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
fn g_through_mcp_holds_the_error_then_the_warning() {
    let mut s = Server::start();
    let (is_error, text) = s.eval(G);
    assert!(is_error, "must fail: {text}");
    let e = lib_error(G);
    assert!(text.starts_with(&e), "error first, as today:\n{text}");
    assert!(
        text[e.len()..].contains(&format!("\n{G_WARNING}")),
        "the warning after the error:\n{text}"
    );
    assert_eq!(meet_warnings(&text), 1, "once:\n{text}");

    let (is_error, text) = s.eval(N);
    assert!(is_error);
    assert_eq!(text, lib_error(N), "no warning: the same text as today");
}
