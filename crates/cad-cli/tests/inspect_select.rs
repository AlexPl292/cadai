//! T172: `cad inspect --part NAME --select SEL` and the MCP `inspect` `select` argument.
//!
//! Provenance of expected values: no number comes from `cad inspect` itself.
//! - The picked set comes from the language: the same selector written after the part in a
//!   `.cad` program (`cad_lang::eval`, `Model::selection`); its `indices` are positions in the
//!   kernel's face or edge list, which is what the `f<N>` / `e<N>` ids of `inspect` count
//!   (`f<i + 1>`).
//! - The face and edge totals come from `Kernel::faces` / `Kernel::edges` of the part.
//! - The filtered lines must equal lines of the full `cad inspect` output (stable ids).

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use cad_kernel::{Kernel, OcctKernel};
use serde_json::{json, Value};

/// The golden part `evals/parts/l_bracket_countersunk`.
fn golden_source() -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../evals/parts/l_bracket_countersunk/model.cad"),
    )
    .unwrap()
}

fn golden_file(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("inspect_select")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("bracket.cad");
    std::fs::write(&f, golden_source()).unwrap();
    f
}

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn ok(o: &Output) -> String {
    assert_eq!(
        o.status.code(),
        Some(0),
        "exit code; stdout:\n{}\nstderr:\n{}",
        stdout(o),
        stderr(o)
    );
    stdout(o)
}

fn fails(o: &Output) -> String {
    let err = stderr(o);
    assert!(
        matches!(o.status.code(), Some(c) if c != 0 && c != 101),
        "expected a clean failure exit code, got {:?}; stdout:\n{}\nstderr:\n{err}",
        o.status.code(),
        stdout(o)
    );
    assert!(!err.contains("panicked"), "must not panic:\n{err}");
    err
}

/// The item lines (`f<N> ...` / `e<N> ...`) of an inspect output.
fn items(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|l| {
            let mut c = l.chars();
            matches!(c.next(), Some('f' | 'e')) && c.next().is_some_and(|d| d.is_ascii_digit())
        })
        .collect()
}

/// The id (`f12`) of an item line.
fn id(line: &str) -> &str {
    line.split(' ').next().unwrap()
}

/// Ids the language picks for `part.<selector>` in the golden program, and the total
/// number of faces or edges of the part.
fn language_pick(part: &str, selector: &str) -> (Vec<String>, usize) {
    let src = format!("{}\nt172_pick = {part}.{selector}\n", golden_source());
    let kernel = OcctKernel;
    let model = cad_lang::eval(&kernel, &src).unwrap_or_else(|e| panic!("{selector}: {e}"));
    let sel = model.selection("t172_pick").expect("selection");
    let shape = &model.parts.iter().find(|(n, _)| n == part).unwrap().1;
    let faces = selector.starts_with("face");
    let total = if faces {
        kernel.faces(shape).unwrap().len()
    } else {
        kernel.edges(shape).unwrap().len()
    };
    let prefix = if faces { 'f' } else { 'e' };
    let ids = sel
        .indices
        .iter()
        .map(|i| format!("{prefix}{}", i + 1))
        .collect();
    (ids, total)
}

const SELECTORS: &[&str] = &[
    "faces(\">Z\")",
    "edges(\"|Z\", min_x=10)",
    "faces(type=\"cylinder\")",
    "faces(type=\"cone\")",
    "edges(concave=true)",
    "faces(created_by=csk)",
    "edge(type=\"circle\", radius=2.25, max_x=1, max_y=13)",
];

#[test]
fn select_lists_the_language_pick_with_full_output_lines() {
    let f = golden_file("pick");
    let f = f.to_str().unwrap();
    let full = ok(&cad(&["inspect", f]));
    let full_items = items(&full);
    for sel in SELECTORS {
        let (want, total) = language_pick("result", sel);
        assert!(!want.is_empty(), "{sel}: the language picks something");
        let out = ok(&cad(&["inspect", f, "--select", sel]));
        let got = items(&out);
        let ids: Vec<&str> = got.iter().map(|l| id(l)).collect();
        assert_eq!(ids, want, "{sel}: ids\n{out}");
        for line in &got {
            assert!(
                full_items.contains(line),
                "{sel}: line `{line}` is not a line of the full output"
            );
        }
        let noun = if sel.starts_with("face") {
            "faces"
        } else {
            "edges"
        };
        let count = format!("{noun} {} of {total}", want.len());
        assert!(
            out.lines().any(|l| l == count),
            "{sel}: count line `{count}`:\n{out}"
        );
        assert!(
            out.len() < full.len() / 2,
            "{sel}: filtered output is short ({} of {} chars)",
            out.len(),
            full.len()
        );
    }
}

#[test]
fn part_inspects_a_named_part() {
    let f = golden_file("part");
    let f = f.to_str().unwrap();
    let kernel = OcctKernel;
    let model = cad_lang::eval(&kernel, &golden_source()).unwrap();
    let body = &model.parts.iter().find(|(n, _)| n == "body").unwrap().1;
    let faces = kernel.faces(body).unwrap().len();
    let edges = kernel.edges(body).unwrap().len();
    let out = ok(&cad(&["inspect", f, "--part", "body"]));
    assert!(
        out.lines().any(|l| l == format!("faces {faces}")),
        "faces header of `body` ({faces}):\n{out}"
    );
    assert!(
        out.lines().any(|l| l == format!("edges {edges}")),
        "edges header of `body` ({edges}):\n{out}"
    );
    assert_eq!(items(&out).len(), faces + edges, "{out}");

    // With a selector: the pick on that part.
    let sel = "faces(\"<X\")";
    let (want, total) = language_pick("holes", sel);
    let out = ok(&cad(&["inspect", f, "--part", "holes", "--select", sel]));
    let ids: Vec<&str> = items(&out).iter().map(|l| id(l)).collect();
    assert_eq!(ids, want, "{out}");
    assert!(
        out.lines()
            .any(|l| l == format!("faces {} of {total}", want.len())),
        "{out}"
    );

    let err = fails(&cad(&["inspect", f, "--part", "nope"]));
    for w in [
        "nope", "body", "csk", "holes", "inner", "outer", "rib", "result",
    ] {
        assert!(err.contains(w), "unknown part error names `{w}`:\n{err}");
    }
}

#[test]
fn bad_selector_is_a_clear_error() {
    let f = golden_file("bad");
    let f = f.to_str().unwrap();
    // A bad selector string, an unknown keyword, a non-selector call, a parse error.
    for sel in [
        "faces(\">Q\")",
        "edges(foo=1)",
        "box(1, 2, 3)",
        "faces(\">Z\"",
        "",
    ] {
        let err = fails(&cad(&["inspect", f, "--select", sel]));
        assert!(
            err.contains(&format!("selector `{sel}`")),
            "`{sel}`: names the selector:\n{err}"
        );
        assert!(err.contains("Hint"), "`{sel}`: has a hint:\n{err}");
    }
    // The valid forms: the selector calls and the selector strings.
    let err = fails(&cad(&["inspect", f, "--select", "box(1, 2, 3)"]));
    for w in ["faces(", "edges(", "\">Z\""] {
        assert!(err.contains(w), "names `{w}`:\n{err}");
    }
    let err = fails(&cad(&["inspect", f, "--select", "faces(\">Q\")"]));
    assert!(err.contains("\">Z\""), "names the selector strings:\n{err}");
    // A missing value is a usage error.
    let o = cad(&["inspect", f, "--select"]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
}

#[test]
fn empty_pick_prints_zero_count() {
    let f = golden_file("empty");
    let f = f.to_str().unwrap();
    let kernel = OcctKernel;
    let model = cad_lang::eval(&kernel, &golden_source()).unwrap();
    let total = kernel.faces(model.result()).unwrap().len();
    let out = ok(&cad(&[
        "inspect",
        f,
        "--select",
        "faces(\">Z\", min_area=1000000)",
    ]));
    assert!(
        out.lines().any(|l| l == format!("faces 0 of {total}")),
        "{out}"
    );
    assert!(items(&out).is_empty(), "{out}");
    assert!(out.contains("no faces match"), "says so:\n{out}");
}

/// Text of one MCP `inspect` call after an `eval` of `src`.
fn mcp_inspect(src: &str, args: Value) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    let msgs = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
               "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                          "clientInfo": {"name": "test", "version": "0"}}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
               "params": {"name": "eval", "arguments": {"source": src}}}),
        json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
               "params": {"name": "inspect", "arguments": args}}),
    ];
    let input: String = msgs.iter().map(|m| format!("{m}\n")).collect();
    {
        use std::io::Write;
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(input.as_bytes()).unwrap();
    }
    let out = child.wait_with_output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let resp: Value = text
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|v| v["id"] == 3)
        .unwrap_or_else(|| panic!("no inspect response:\n{text}"));
    let result = &resp["result"];
    let body = result["content"]
        .as_array()
        .unwrap_or_else(|| panic!("{resp}"))
        .iter()
        .filter_map(|c| c["text"].as_str())
        .collect::<Vec<_>>()
        .join("\n");
    (result["isError"].as_bool().unwrap_or(false), body)
}

#[test]
fn mcp_gives_the_cli_text() {
    let f = golden_file("mcp");
    let f = f.to_str().unwrap();
    let src = golden_source();
    let cases: &[(Option<&str>, Option<&str>)] = &[
        (None, Some("faces(type=\"cylinder\")")),
        (Some("holes"), Some("edges(\"|Z\", min_x=10)")),
        (Some("body"), None),
        (None, Some("faces(\">Z\", min_area=1000000)")),
    ];
    for (part, sel) in cases {
        let mut args = vec!["inspect", f];
        let mut margs = serde_json::Map::new();
        if let Some(p) = part {
            args.extend(["--part", p]);
            margs.insert("part".into(), json!(p));
        }
        if let Some(s) = sel {
            args.extend(["--select", s]);
            margs.insert("select".into(), json!(s));
        }
        let cli = ok(&cad(&args));
        let (err, text) = mcp_inspect(&src, Value::Object(margs));
        assert!(!err, "{part:?} {sel:?}: {text}");
        assert_eq!(
            text.trim_end(),
            cli.trim_end(),
            "{part:?} {sel:?}: same text"
        );
    }
    // A bad selector is a tool error with the CLI message.
    let sel = "faces(\">Q\")";
    let cli = fails(&cad(&["inspect", f, "--select", sel]));
    let (err, text) = mcp_inspect(&src, json!({"select": sel}));
    assert!(err, "{text}");
    assert!(
        cli.contains(text.trim_end()),
        "CLI error contains the MCP text:\nCLI: {cli}\nMCP: {text}"
    );
}

#[test]
fn docs_name_the_options() {
    let help = stdout(&cad(&["help"]));
    let line = help
        .lines()
        .find(|l| l.trim_start().starts_with("inspect "))
        .unwrap_or_else(|| panic!("inspect line:\n{help}"));
    assert!(
        line.contains("--part") && line.contains("--select"),
        "{line}"
    );
    let skill = stdout(&cad(&["skills", "show", "cadai-modeling"]));
    assert!(
        skill
            .lines()
            .any(|l| l.contains("cad inspect") && l.contains("--select")),
        "cadai-modeling names --select:\n{skill}"
    );
    // MCP: the tool schema has `select`.
    let mut child = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let mut stdin = child.stdin.take().unwrap();
        let msgs = [
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize",
                   "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                              "clientInfo": {"name": "test", "version": "0"}}}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}}),
        ];
        for m in msgs {
            writeln!(stdin, "{m}").unwrap();
        }
    }
    let out = child.wait_with_output().unwrap();
    let list: Value = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .find(|v| v["id"] == 2)
        .unwrap();
    let inspect = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "inspect")
        .unwrap()
        .clone();
    assert!(
        inspect["inputSchema"]["properties"]["select"].is_object(),
        "{inspect}"
    );
}

/// Review of T172: errors name the real cause.
#[test]
fn selector_errors_name_the_real_cause() {
    let f = golden_file("cause");
    let f = f.to_str().unwrap();
    // A set expression starts with `faces(`: the error must not claim it does not.
    let err = fails(&cad(&[
        "inspect",
        f,
        "--select",
        "faces(\">Z\") + faces(\"<Z\")",
    ]));
    assert!(
        !err.contains("must start with"),
        "set expression error names the real cause:\n{err}"
    );
    assert!(err.contains("Hint"), "{err}");
    // The part as first argument: the fix is to drop it, not to write a literal.
    let err = fails(&cad(&["inspect", f, "--select", "faces(result, \">Z\")"]));
    assert!(
        !err.contains("literal"),
        "part argument error names the real cause:\n{err}"
    );
    assert!(err.contains("Hint"), "{err}");
}

/// T218: a selector may pick from the edges of selected faces.
#[test]
fn select_edges_of_selected_faces() {
    let f = golden_file("face_edges");
    let f = f.to_str().unwrap();
    let kernel = OcctKernel;
    let total = {
        let model = cad_lang::eval(&kernel, &golden_source()).unwrap();
        kernel.edges(model.result()).unwrap().len()
    };
    for sel in [
        "face(\"<X\").edges()",
        "faces(type=\"cylinder\").edges(\"%CIRCLE\")",
    ] {
        let src = format!("{}\nt218_pick = result.{sel}\n", golden_source());
        let model = cad_lang::eval(&kernel, &src).unwrap_or_else(|e| panic!("{sel}: {e}"));
        let want: Vec<String> = model
            .selection("t218_pick")
            .expect("selection")
            .indices
            .iter()
            .map(|i| format!("e{}", i + 1))
            .collect();
        assert!(!want.is_empty() && want.len() < total, "{sel}: {want:?}");
        let out = ok(&cad(&["inspect", f, "--select", sel]));
        let ids: Vec<&str> = items(&out).iter().map(|l| id(l)).collect();
        assert_eq!(ids, want, "{sel}:\n{out}");
        let count = format!("edges {} of {total}", want.len());
        assert!(out.lines().any(|l| l == count), "{sel}: `{count}`:\n{out}");
        let (is_err, text) = mcp_inspect(&golden_source(), json!({ "select": sel }));
        assert!(!is_err, "{text}");
        assert_eq!(text.trim_end(), out.trim_end(), "{sel}: MCP text");
    }
    // No such face: an empty pick that says which selector matched nothing.
    let sel = "faces(\">Z\", min_area=1000000).edges()";
    let out = ok(&cad(&["inspect", f, "--select", sel]));
    assert!(
        out.lines().any(|l| l == format!("edges 0 of {total}")),
        "{out}"
    );
    assert!(out.contains("no faces match"), "names the cause:\n{out}");
}

/// Review of T218: a wrong edge selector is an error also when the face selector matches
/// nothing.
#[test]
fn edge_selector_is_checked_without_a_face() {
    let f = golden_file("face_edges_review");
    let f = f.to_str().unwrap();
    let sel = "faces(\">Z\", min_area=1000000).edges(\"+Z\")";
    let err = fails(&cad(&["inspect", f, "--select", sel]));
    assert!(err.contains("edges have no normal"), "{err}");
}
