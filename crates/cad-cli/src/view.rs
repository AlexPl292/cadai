//! `cad view`: a local browser viewer of a `.cad` file with live reload.
//!
//! The server binds a loopback address only and answers only requests whose `Host` header is
//! `localhost`, `127.0.0.1` or `[::1]` (a guard against DNS rebinding). Routes:
//! - `GET /`: the viewer page (`view.html`, plain WebGL, no network).
//! - `GET /status`: `{"version": n, "error": null | "..."}`; the page polls it.
//! - `GET /model`: the result part as a JSON mesh:
//!   `{"version": n, "bbox": {"min": [x, y, z], "max": [x, y, z]}, "triangles": t,
//!   "positions": [x, y, z, ...], "indices": [i, j, k, ...], "edges": [[x, y, z, ...], ...]}`.
//!   `bbox` is the one of `cad eval`; `edges` has one polyline per B-rep edge, seam edges left
//!   out (as in the PNG preview). When the last evaluation failed: status 422 and
//!   `{"version": n, "error": "..."}`.
//!
//! The main thread owns the kernel: it evaluates the file, then reads the file every
//! [`POLL`] and evaluates it again when its text changes. Request threads only read the
//! JSON text it stores.

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use cad_kernel::deadline::Scope;
use cad_kernel::{Kernel, OcctKernel};
use cad_lang::Session;
use serde_json::json;

/// The viewer page.
const PAGE: &str = include_str!("view.html");

/// Port when `--port` is not given.
pub const DEFAULT_PORT: u16 = 8317;

/// Time between two reads of the model file.
pub const POLL: Duration = Duration::from_millis(100);

/// Largest request head read; a longer one is refused.
const MAX_HEAD: usize = 8 * 1024;

/// What the server answers, updated after every evaluation.
struct State {
    /// Counts the evaluations.
    version: u64,
    /// JSON of the last good model (without `version`).
    model: Option<String>,
    /// Error of the last evaluation, if it failed.
    error: Option<String>,
}

/// Runs `cad view <file> [options]` until the process is killed. Options: `--port N`,
/// `--bind ADDR` (a loopback address), `--no-open`.
pub fn run(file: &str, opts: &[&str], limit: Duration) -> Result<(), String> {
    let mut port = DEFAULT_PORT;
    let mut bind = IpAddr::V4(Ipv4Addr::LOCALHOST);
    let mut open = true;
    let mut rest = opts;
    loop {
        match rest {
            [] => break,
            ["--port", v, more @ ..] => {
                port = v.parse().map_err(|_| {
                    format!("`--port` must be a port number 0..65535 (0: any free port), got `{v}`")
                })?;
                rest = more;
            }
            ["--bind", v, more @ ..] => {
                bind = v.parse().map_err(|_| {
                    format!("`--bind` must be an IP address such as 127.0.0.1, got `{v}`")
                })?;
                rest = more;
            }
            ["--no-open", more @ ..] => {
                open = false;
                rest = more;
            }
            _ => return Err(format!("view: unexpected arguments {opts:?}")),
        }
    }
    if !bind.is_loopback() {
        return Err(format!(
            "view: refusing to bind {bind}: it is not a loopback address, so other machines \
             could read the model. Hint: leave out `--bind` (127.0.0.1) or use ::1."
        ));
    }

    let kernel = OcctKernel;
    let mut source = read(file);
    let state = Arc::new(Mutex::new(State {
        version: 0,
        model: None,
        error: None,
    }));
    evaluate(&kernel, file, &source, limit, &state);

    let listener = TcpListener::bind((bind, port))
        .map_err(|e| format!("view: cannot listen on {bind} port {port}: {e}. Hint: use another `--port`, or 0 for any free port."))?;
    let addr = listener
        .local_addr()
        .map_err(|e| format!("view: no local address: {e}"))?;
    let url = format!("http://{addr}/");
    println!("cad view: serving {file} until Ctrl-C at {url}");
    let _ = std::io::stdout().flush();
    if open {
        open_browser(&url);
    }

    let shared = Arc::clone(&state);
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let state = Arc::clone(&shared);
            std::thread::spawn(move || handle(stream, &state));
        }
    });

    loop {
        std::thread::sleep(POLL);
        let now = read(file);
        if now != source {
            source = now;
            evaluate(&kernel, file, &source, limit, &state);
        }
    }
}

/// The text of `file`, or the read error.
fn read(file: &str) -> Result<String, String> {
    std::fs::read_to_string(file).map_err(|e| format!("{file}: cannot read the model file: {e}."))
}

/// Evaluates `source` in a new session and stores the result in `state`.
fn evaluate(
    kernel: &OcctKernel,
    file: &str,
    source: &Result<String, String>,
    limit: Duration,
    state: &Mutex<State>,
) {
    let result = source.clone().and_then(|src| {
        let _window = Scope::start(limit);
        let mut session = Session::new(kernel);
        session.eval(&src).map_err(|e| format!("{file}: {e}"))?;
        let shape = session.model().expect("a model is committed").result();
        model_json(kernel, shape).map_err(|e| format!("{file}: {e}"))
    });
    let mut s = state.lock().unwrap_or_else(|p| p.into_inner());
    s.version += 1;
    match result {
        Ok(model) => {
            s.model = Some(model);
            s.error = None;
        }
        Err(e) => s.error = Some(e),
    }
}

/// The `/model` JSON of `shape` without `version`, as an object body (`"bbox": ...`).
fn model_json<K: Kernel>(kernel: &K, shape: &K::Shape) -> Result<String, String> {
    let bbox = kernel.metrics(shape).map_err(|e| e.to_string())?.bbox;
    let (mesh, edges) = kernel
        .mesh_with_edges(
            shape,
            crate::mesh_tolerance(kernel, shape).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
    let positions: Vec<f64> = mesh.positions.iter().flatten().copied().collect();
    let indices: Vec<u32> = mesh.triangles.iter().flatten().copied().collect();
    let edges: Vec<Vec<f64>> = edges
        .iter()
        .map(|l| l.iter().flatten().copied().collect())
        .collect();
    let body = json!({
        "bbox": {"min": bbox.min, "max": bbox.max},
        "triangles": mesh.triangles.len(),
        "positions": positions,
        "indices": indices,
        "edges": edges,
    });
    let text = body.to_string();
    Ok(text[1..text.len() - 1].to_string())
}

/// Answers one request on `stream`.
fn handle(mut stream: TcpStream, state: &Mutex<State>) {
    let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
    let Some(head) = read_head(&mut stream) else {
        return;
    };
    let (status, kind, body) = respond(&head, state);
    let reason = match status {
        200 => "OK",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        422 => "Unprocessable Entity",
        _ => "Bad Request",
    };
    let header = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

/// The request head up to the blank line, or `None` when it is too long, too slow or broken.
fn read_head(stream: &mut TcpStream) -> Option<String> {
    let mut head = Vec::new();
    let mut buf = [0u8; 1024];
    while !head.windows(4).any(|w| w == b"\r\n\r\n") {
        let n = stream.read(&mut buf).ok()?;
        if n == 0 || head.len() + n > MAX_HEAD {
            return None;
        }
        head.extend_from_slice(&buf[..n]);
    }
    String::from_utf8(head).ok()
}

/// (status, content type, body) for the request `head`.
fn respond(head: &str, state: &Mutex<State>) -> (u16, &'static str, String) {
    const TEXT: &str = "text/plain; charset=utf-8";
    const JSON: &str = "application/json";
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or("").split_whitespace();
    let (method, target) = (first.next().unwrap_or(""), first.next().unwrap_or(""));
    let host = lines
        .filter_map(|l| l.split_once(':'))
        .find(|(name, _)| name.trim().eq_ignore_ascii_case("host"))
        .map(|(_, v)| v.trim());
    if !host.is_some_and(local_host) {
        return (
            403,
            TEXT,
            "forbidden: the Host header must be localhost or 127.0.0.1\n".into(),
        );
    }
    if method != "GET" {
        return (405, TEXT, "only GET is supported\n".into());
    }
    let path = target.split('?').next().unwrap_or("");
    let s = state.lock().unwrap_or_else(|p| p.into_inner());
    let version = s.version;
    match path {
        "/" | "/index.html" => (200, "text/html; charset=utf-8", PAGE.to_string()),
        "/status" => (
            200,
            JSON,
            json!({"version": version, "error": s.error}).to_string(),
        ),
        "/model" => match (&s.error, &s.model) {
            (None, Some(m)) => (200, JSON, format!("{{\"version\":{version},{m}}}")),
            (e, _) => (
                422,
                JSON,
                json!({"version": version, "error": e.clone().unwrap_or_default()}).to_string(),
            ),
        },
        _ => (
            404,
            TEXT,
            format!("no route `{path}`; routes: /, /model, /status\n"),
        ),
    }
}

/// `host` (a `Host` header value) names this machine: `localhost`, `127.0.0.1` or `[::1]`,
/// with an optional port.
fn local_host(host: &str) -> bool {
    let name = match host.strip_prefix('[') {
        Some(v6) => match v6.split_once(']') {
            Some((addr, rest)) if rest.is_empty() || port_suffix(rest) => {
                return addr == "::1";
            }
            _ => return false,
        },
        None => match host.split_once(':') {
            Some((name, rest)) if port_suffix(&format!(":{rest}")) => name,
            Some(_) => return false,
            None => host,
        },
    };
    name.eq_ignore_ascii_case("localhost") || name == "127.0.0.1"
}

/// `text` is `:` and a port number.
fn port_suffix(text: &str) -> bool {
    text.strip_prefix(':')
        .is_some_and(|p| !p.is_empty() && p.parse::<u16>().is_ok())
}

/// Opens `url` in the default browser; a failure prints a note.
fn open_browser(url: &str) {
    let mut cmd = if cfg!(target_os = "macos") {
        std::process::Command::new("open")
    } else if cfg!(windows) {
        let mut c = std::process::Command::new("cmd");
        c.args(["/c", "start", ""]);
        c
    } else {
        std::process::Command::new("xdg-open")
    };
    if let Err(e) = cmd.arg(url).spawn() {
        println!("cad view: cannot open a browser ({e}); open {url} yourself");
    }
}

#[cfg(test)]
mod tests {
    use super::local_host;

    #[test]
    fn local_hosts() {
        for h in [
            "localhost",
            "LOCALHOST:80",
            "127.0.0.1",
            "127.0.0.1:8317",
            "[::1]",
            "[::1]:1",
        ] {
            assert!(local_host(h), "{h}");
        }
        for h in [
            "",
            "evil.example",
            "127.0.0.1.evil.example",
            "localhost.evil.example:80",
            "localhost:",
            "localhost:x",
            "127.0.0.1:99999",
            "[::2]",
            "[::1]x",
            "0.0.0.0",
        ] {
            assert!(!local_host(h), "{h}");
        }
    }
}
