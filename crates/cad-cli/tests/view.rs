//! T190: `cad view`, the local browser viewer.
//!
//! Provenance of expected values: no value comes from the viewer itself.
//! - Triangle count: the binary STL of `cad export` (same mesher, same tolerance).
//! - Bounding box: the `bbox` line of `cad eval`.
//! - Edge count: the `edges N` header of `cad inspect`. The notch part has only line edges, so
//!   it has no seam edges (the viewer leaves seams out, like the PNG preview).
//! - box(10, 20, 30) → box(10, 20, 40): bbox z max 30 → 40 (analytic).
//! - BAD: unknown function `boxx` at line 2, col 5 (a function call is at its name).

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Output, Stdio};
use std::time::Duration;

use cad_kernel::testing::HANG_GUARD;
use serde_json::Value;

const BOX: &str = "result = box(10, 20, 30)\n";
const TALL: &str = "result = box(10, 20, 40)\n";
/// A box with a step cut out of one end: line edges only.
const NOTCH: &str = "base = box(40, 20, 10)\n\
                     cut = box(10, 20, 5).translate([30, 0, 5])\n\
                     result = base - cut\n";
const BAD: &str = "a = box(1, 2, 3)\nb = boxx(1, 2, 3)\n";

fn dir(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("view")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write(dir: &Path, name: &str, src: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, src).unwrap();
    p
}

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

/// A running `cad view`; killed on drop.
struct Server {
    child: Child,
    port: u16,
    _out: BufReader<ChildStdout>,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Starts `cad view <file> --port 0 --no-open` and reads the URL line.
fn serve(file: &Path) -> Server {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(["view", file.to_str().unwrap(), "--port", "0", "--no-open"])
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("run cad view");
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut port = None;
    let mut seen = String::new();
    for _ in 0..20 {
        let mut line = String::new();
        if out.read_line(&mut line).unwrap_or(0) == 0 {
            break;
        }
        seen.push_str(&line);
        if let Some(rest) = line.split("http://").nth(1) {
            let host_port = rest.trim().trim_end_matches('/');
            let (host, p) = host_port.rsplit_once(':').expect("URL with a port");
            assert_eq!(host, "127.0.0.1", "the URL is on 127.0.0.1: {line}");
            port = Some(p.parse::<u16>().expect("port number"));
            break;
        }
    }
    let Some(port) = port else {
        let _ = child.kill();
        panic!("cad view printed no http:// URL:\n{seen}");
    };
    Server {
        child,
        port,
        _out: out,
    }
}

/// (status, headers, body) of `GET path` with the `Host` header `host`.
fn get_with_host(port: u16, path: &str, host: &str) -> (u16, String, String) {
    let mut s = TcpStream::connect(("127.0.0.1", port)).expect("connect to cad view");
    s.set_read_timeout(Some(HANG_GUARD)).unwrap();
    write!(
        s,
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut raw = Vec::new();
    s.read_to_end(&mut raw).expect("read the response");
    let raw = String::from_utf8_lossy(&raw).into_owned();
    let (head, body) = raw.split_once("\r\n\r\n").expect("HTTP head and body");
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or_else(|| panic!("no status in `{head}`"));
    (status, head.to_string(), body.to_string())
}

fn get(server: &Server, path: &str) -> (u16, String, String) {
    get_with_host(server.port, path, &format!("127.0.0.1:{}", server.port))
}

fn json(body: &str) -> Value {
    serde_json::from_str(body).unwrap_or_else(|e| panic!("not JSON ({e}):\n{body}"))
}

/// `bbox x a..b y c..d z e..f` of `cad eval` as (min, max).
fn eval_bbox(file: &Path) -> ([f64; 3], [f64; 3]) {
    let o = cad(&["eval", file.to_str().unwrap()]);
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    let line = out
        .lines()
        .find_map(|l| l.trim().strip_prefix("bbox x "))
        .unwrap_or_else(|| panic!("no bbox line in:\n{out}"));
    let words: Vec<&str> = line.split_whitespace().collect();
    // `a..b y c..d z e..f`
    let range = |w: &str| {
        let (a, b) = w.split_once("..").expect("a..b");
        (a.parse::<f64>().unwrap(), b.parse::<f64>().unwrap())
    };
    let (x, y, z) = (range(words[0]), range(words[2]), range(words[4]));
    ([x.0, y.0, z.0], [x.1, y.1, z.1])
}

fn triple(v: &Value) -> [f64; 3] {
    let a = v.as_array().expect("an [x, y, z] array");
    assert_eq!(a.len(), 3);
    [0, 1, 2].map(|i| a[i].as_f64().unwrap())
}

#[test]
fn view_serves_the_page_and_the_model() {
    let d = dir("serve");
    let f = write(&d, "notch.cad", NOTCH);
    let server = serve(&f);

    let (status, head, page) = get(&server, "/");
    assert_eq!(status, 200, "GET /:\n{head}");
    assert!(head.to_ascii_lowercase().contains("text/html"), "{head}");
    assert!(page.contains("<canvas"), "the page draws on a canvas");
    for label in [
        "Fit", "Front", "Back", "Top", "Bottom", "Left", "Right", "Iso",
    ] {
        assert!(
            page.contains(&format!(">{label}<")),
            "the page has a `{label}` button"
        );
    }
    for net in ["https://", "http://", "//cdn", "<script src"] {
        assert!(
            !page.contains(net),
            "the page loads nothing over the network: `{net}`"
        );
    }

    let (status, head, body) = get(&server, "/model");
    assert_eq!(status, 200, "GET /model:\n{head}\n{body}");
    assert!(
        head.to_ascii_lowercase().contains("application/json"),
        "{head}"
    );
    let m = json(&body);
    assert!(m.get("error").is_none(), "no error: {body}");

    // Triangles: same count as the STL export.
    let stl = d.join("notch.stl");
    let o = cad(&["export", f.to_str().unwrap(), stl.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "export STL");
    let bytes = std::fs::read(&stl).unwrap();
    let stl_triangles = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as u64;
    let indices = m["indices"].as_array().expect("indices");
    let positions = m["positions"].as_array().expect("positions");
    assert_eq!(
        m["triangles"].as_u64(),
        Some(stl_triangles),
        "triangle count"
    );
    assert_eq!(
        indices.len() as u64,
        3 * stl_triangles,
        "3 indices per triangle"
    );
    assert_eq!(positions.len() % 3, 0, "flat xyz positions");
    let points = positions.len() as u64 / 3;
    assert!(
        indices
            .iter()
            .all(|i| i.as_u64().is_some_and(|i| i < points)),
        "every index names a position"
    );

    // Bounding box: as `cad eval`.
    let (lo, hi) = eval_bbox(&f);
    let (mlo, mhi) = (triple(&m["bbox"]["min"]), triple(&m["bbox"]["max"]));
    for i in 0..3 {
        assert!(
            (mlo[i] - lo[i]).abs() < 1e-3,
            "bbox min {mlo:?} vs eval {lo:?}"
        );
        assert!(
            (mhi[i] - hi[i]).abs() < 1e-3,
            "bbox max {mhi:?} vs eval {hi:?}"
        );
    }

    // Edges: one polyline per B-rep edge, as many as `cad inspect` lists.
    let o = cad(&["inspect", f.to_str().unwrap()]);
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    let inspect_edges: usize = out
        .lines()
        .find_map(|l| l.strip_prefix("edges "))
        .and_then(|n| n.trim().parse().ok())
        .unwrap_or_else(|| panic!("no `edges N` line in:\n{out}"));
    let edges = m["edges"].as_array().expect("edges");
    assert_eq!(edges.len(), inspect_edges, "edge count as `cad inspect`");
    for e in edges {
        let p = e.as_array().expect("an edge is a flat xyz array");
        assert!(p.len() >= 6 && p.len() % 3 == 0, "a polyline of 2+ points");
    }
}

/// Polls `/model` until `done` holds on (status, body).
fn poll(server: &Server, done: impl Fn(u16, &str) -> bool) {
    const PAUSE: Duration = Duration::from_millis(50);
    let mut last = String::new();
    for _ in 0..HANG_GUARD.as_millis() / PAUSE.as_millis() {
        let (status, _, body) = get(server, "/model");
        if done(status, &body) {
            return;
        }
        last = format!("{status} {body}");
        std::thread::sleep(PAUSE);
    }
    panic!("the change does not show; last /model: {last}");
}

/// A change shows within 1 s (T190 criterion): the wait for the next read of the file and one
/// evaluation. The evaluation of these boxes takes milliseconds on an idle machine and longer
/// on a loaded one, so the check bounds the wait, which the server chooses (T210).
#[test]
fn view_reads_the_file_often_enough() {
    assert!(cad_cli::view::POLL <= Duration::from_millis(500));
}

#[test]
fn view_reloads_the_model_when_the_file_changes() {
    let d = dir("reload");
    let f = write(&d, "part.cad", BOX);
    let server = serve(&f);
    let zmax = |body: &str| triple(&json(body)["bbox"]["max"])[2];
    let (status, _, body) = get(&server, "/model");
    assert_eq!(status, 200, "{body}");
    assert!((zmax(&body) - 30.0).abs() < 1e-6, "{body}");
    let v0 = json(&body)["version"].as_u64().expect("version");

    std::fs::write(&f, TALL).unwrap();
    poll(&server, |s, b| s == 200 && (zmax(b) - 40.0).abs() < 1e-6);
    let (_, _, body) = get(&server, "/model");
    assert!(json(&body)["version"].as_u64().unwrap() > v0, "new version");

    std::fs::write(&f, BAD).unwrap();
    poll(&server, |s, b| s != 200 && json(b).get("error").is_some());
    let (_, _, body) = get(&server, "/model");
    let err = json(&body)["error"].as_str().unwrap().to_string();
    assert!(
        err.contains("line 2, col 5") && err.contains("boxx"),
        "{err}"
    );
    let (status, _, st) = get(&server, "/status");
    assert_eq!(status, 200, "{st}");
    assert!(
        json(&st)["error"]
            .as_str()
            .is_some_and(|e| e.contains("boxx")),
        "{st}"
    );

    std::fs::write(&f, BOX).unwrap();
    poll(&server, |s, b| s == 200 && (zmax(b) - 30.0).abs() < 1e-6);
}

#[test]
fn view_serves_an_error_of_the_first_evaluation() {
    let d = dir("first_error");
    let f = write(&d, "bad.cad", BAD);
    let server = serve(&f);
    let (status, _, body) = get(&server, "/model");
    assert_ne!(status, 200, "{body}");
    let err = json(&body)["error"].as_str().unwrap().to_string();
    assert!(err.contains("line 2, col 5"), "{err}");
    let (status, _, _) = get(&server, "/");
    assert_eq!(status, 200, "the page is served while the model fails");
}

#[test]
fn view_refuses_a_non_loopback_bind() {
    let d = dir("bind");
    let f = write(&d, "box.cad", BOX);
    for addr in ["0.0.0.0", "192.168.1.10", "::"] {
        let o = cad(&["view", f.to_str().unwrap(), "--bind", addr, "--no-open"]);
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(
            matches!(o.status.code(), Some(c) if c != 0 && c != 101),
            "--bind {addr} must fail cleanly, got {:?}: {err}",
            o.status.code()
        );
        assert!(
            err.contains("loopback"),
            "--bind {addr}: the error says why: {err}"
        );
    }
}

#[test]
fn view_refuses_a_foreign_host_header() {
    let d = dir("host");
    let f = write(&d, "box.cad", BOX);
    let server = serve(&f);
    let p = server.port;
    for host in [
        "evil.example".to_string(),
        format!("evil.example:{p}"),
        format!("127.0.0.1.evil.example:{p}"),
        format!("localhost.evil.example:{p}"),
    ] {
        for path in ["/", "/model", "/status"] {
            let (status, _, _) = get_with_host(p, path, &host);
            assert_eq!(status, 403, "Host `{host}` {path}");
        }
    }
    for host in [
        format!("127.0.0.1:{p}"),
        format!("localhost:{p}"),
        "localhost".to_string(),
    ] {
        let (status, _, _) = get_with_host(p, "/", &host);
        assert_eq!(status, 200, "Host `{host}`");
    }
}

#[test]
fn help_and_readme_name_the_view_command() {
    let o = cad(&["--help"]);
    let help = String::from_utf8_lossy(&o.stdout);
    assert!(
        help.contains("view <file.cad> [--port N] [--no-open]"),
        "cad --help names `view`:\n{help}"
    );
    let readme =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../README.md"))
            .unwrap();
    assert!(readme.contains("cad view "), "README names `cad view`");
}
