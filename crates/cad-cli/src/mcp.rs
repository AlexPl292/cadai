//! MCP server over stdio: one JSON-RPC 2.0 message per line.
//!
//! Two protocol eras: `initialize` (2024-11-05 to 2025-06-18) and the stateless revision
//! 2026-07-28 (`server/discover`, the version in every request's `_meta`). Product skills are
//! served by the Skills extension (`skills/list`, `skills/get`, `resources/read` of
//! `skill://<name>/<file>`) and by the `spec` tool.
//!
//! Tools: `eval`, `history` (undo, checkpoint, restore), `inspect`, `export` (files, inline
//! PNG preview, and a slice into G-code with a `printer`), `spec` (language reference, one section of it with `topic`, or a product skill with `skill` and `file`). A tool that fails returns `isError: true` with the message; a request
//! the server cannot serve (unknown method or tool, bad arguments, bad JSON) gets a JSON-RPC
//! error. The server keeps running after every error.

use std::io::{BufRead, Write};
use std::path::Path;
use std::time::Duration;

use base64::Engine;
use cad_kernel::deadline::Scope;
use cad_kernel::OcctKernel;
use cad_lang::Session;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// `initialize` protocol versions the server speaks, oldest first; the last one is the default.
const VERSIONS: &[&str] = &["2024-11-05", "2025-03-26", "2025-06-18"];

/// The stateless protocol revision: no `initialize`, `server/discover` and request `_meta`.
const MODERN: &str = "2026-07-28";
/// Request `_meta` key that names the protocol revision of a modern request.
const META_VERSION: &str = "io.modelcontextprotocol/protocolVersion";
const SKILLS_EXTENSION: &str = "io.modelcontextprotocol/skills";

const UNSUPPORTED_VERSION: i64 = -32022;
const PARSE_ERROR: i64 = -32700;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// Serves MCP requests from `input` until end of input; writes responses to `output`.
/// `limit` is the time window of one tool call unless `eval` or `export` sets its own
/// `timeout`.
pub fn serve(input: impl BufRead, mut output: impl Write, limit: Duration) -> std::io::Result<()> {
    let kernel = OcctKernel;
    let mut server = Server {
        session: Session::new(&kernel),
        kernel: &kernel,
        limit,
    };
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(reply) = server.handle(&line) {
            writeln!(output, "{reply}")?;
            output.flush()?;
        }
    }
    Ok(())
}

struct Server<'k> {
    kernel: &'k OcctKernel,
    session: Session<'k, OcctKernel>,
    limit: Duration,
}

/// A JSON-RPC error: code and message.
type RpcError = (i64, String);

/// One content item of a tool result.
enum Output {
    Text(String),
    Image(Vec<u8>),
}

impl<'k> Server<'k> {
    /// The response to one message, or `None` for a notification.
    fn handle(&mut self, line: &str) -> Option<Value> {
        let msg: Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(e) => {
                return Some(error(
                    Value::Null,
                    (PARSE_ERROR, format!("invalid JSON: {e}")),
                ))
            }
        };
        let id = msg.get("id").cloned();
        let method = msg.get("method").and_then(Value::as_str);
        if msg.get("method").is_none()
            && (msg.get("result").is_some() || msg.get("error").is_some())
        {
            return None;
        }
        let valid_id = id
            .as_ref()
            .is_none_or(|v| v.is_string() || v.is_number() || v.is_null());
        let Some(method) = method.filter(|_| msg["jsonrpc"] == "2.0" && valid_id) else {
            return Some(error(
                id.filter(|_| valid_id).unwrap_or(Value::Null),
                (
                    -32600,
                    "Expected JSON-RPC 2.0, a string method and a string or numeric request id."
                        .into(),
                ),
            ));
        };
        let id = id?;
        let params = msg.get("params").cloned().unwrap_or(json!({}));
        let asked = params.get("_meta").and_then(|m| m.get(META_VERSION));
        if let Some(v) = asked.filter(|v| v.as_str() != Some(MODERN)) {
            let shown = v.as_str().map_or_else(
                || format!("{v} (it must be a string)"),
                |s| format!("`{s}`"),
            );
            return Some(json!({"jsonrpc": "2.0", "id": id, "error": {
                "code": UNSUPPORTED_VERSION,
                "message": format!(
                    "Unsupported protocol version {shown}. Hint: send `{MODERN}` in request \
                    `_meta`, or open the session with `initialize` for {}.",
                    VERSIONS.join(", ")
                ),
                "data": {"supported": [MODERN], "requested": v},
            }}));
        }
        Some(match self.dispatch(method, &params) {
            Ok(mut result) => {
                if asked.is_some() {
                    if let Some(obj) = result.as_object_mut() {
                        obj.entry("resultType").or_insert(json!("complete"));
                    }
                }
                json!({"jsonrpc": "2.0", "id": id, "result": result})
            }
            Err(e) => error(id, e),
        })
    }

    fn dispatch(&mut self, method: &str, params: &Value) -> Result<Value, RpcError> {
        match method {
            "initialize" => {
                let asked = params.get("protocolVersion").and_then(Value::as_str);
                let version = asked
                    .filter(|v| VERSIONS.contains(v))
                    .unwrap_or(VERSIONS[VERSIONS.len() - 1]);
                Ok(json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {}},
                    "serverInfo": {"name": "cadai", "version": env!("CARGO_PKG_VERSION")},
                    "instructions": instructions(),
                }))
            }
            "server/discover" => Ok(cacheable(json!({
                "supportedVersions": [MODERN],
                "capabilities": {
                    "tools": {},
                    "resources": {},
                    "extensions": {SKILLS_EXTENSION: {}},
                },
                "_meta": {"io.modelcontextprotocol/serverInfo":
                    {"name": "cadai", "version": env!("CARGO_PKG_VERSION")}},
                "instructions": instructions(),
            }))),
            "skills/list" => Ok(cacheable(json!({
                "skills": crate::skills::list()
                    .iter()
                    .map(|s| skill_entry(s.name))
                    .collect::<Vec<_>>(),
            }))),
            "skills/get" => {
                let uri = uri_param(params, method)?;
                let name = uri
                    .strip_prefix("skill://")
                    .and_then(|r| r.strip_suffix("/SKILL.md"))
                    .filter(|n| crate::skills::list().iter().any(|s| s.name == *n))
                    .ok_or_else(|| (INVALID_PARAMS, unknown_skill_uri(uri)))?;
                Ok(cacheable(json!({"skill": skill_entry(name)})))
            }
            "resources/list" => Ok(json!({"resources": []})),
            "resources/read" => {
                let uri = uri_param(params, method)?;
                let text = uri
                    .strip_prefix("skill://")
                    .and_then(|r| r.split_once('/'))
                    .and_then(|(skill, file)| {
                        crate::skills::files(skill)
                            .into_iter()
                            .find(|(f, _)| *f == file)
                            .map(|(_, t)| t)
                    })
                    .ok_or_else(|| (INVALID_PARAMS, unknown_skill_uri(uri)))?;
                Ok(cacheable(json!({"contents": [{
                    "uri": uri,
                    "mimeType": mime_type(uri),
                    "text": text,
                }]})))
            }
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": tools()})),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).ok_or((
                    INVALID_PARAMS,
                    "tools/call needs a string `name`.".to_string(),
                ))?;
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                if !args.is_object() {
                    return Err((
                        INVALID_PARAMS,
                        "tools/call arguments must be an object.".into(),
                    ));
                }
                let content = match self.call(name, &args)? {
                    Ok(out) => (out, false),
                    Err(text) => (vec![Output::Text(text)], true),
                };
                Ok(json!({
                    "content": content.0.into_iter().map(content_json).collect::<Vec<_>>(),
                    "isError": content.1,
                }))
            }
            _ => Err((METHOD_NOT_FOUND, format!("unknown method `{method}`."))),
        }
    }

    /// Runs tool `name`. The outer error is a protocol error; the inner one is a tool error.
    fn call(&mut self, name: &str, args: &Value) -> Result<Result<Vec<Output>, String>, RpcError> {
        let text = |r: Result<String, String>| r.map(|t| vec![Output::Text(t)]);
        let limit = match name {
            "eval" | "export" => timeout_arg(args, name)?.unwrap_or(self.limit),
            _ => self.limit,
        };
        let _window = Scope::start(limit);
        match name {
            "eval" => {
                let src =
                    string_arg(args, "source", name)?.ok_or_else(|| missing("source", name))?;
                Ok(text(
                    self.session
                        .eval_with_warnings(&src)
                        .map_err(|e| e.to_string()),
                ))
            }
            "history" => {
                let action =
                    string_arg(args, "action", name)?.ok_or_else(|| missing("action", name))?;
                let label = string_arg(args, "name", name)?;
                let need_name = || {
                    label.clone().ok_or_else(|| {
                        format!("history action `{action}` needs a checkpoint `name`.")
                    })
                };
                Ok(text(match action.as_str() {
                    "undo" => self.session.undo().map_err(|e| e.to_string()),
                    "checkpoint" => need_name().and_then(|n| {
                        self.session
                            .checkpoint(&n)
                            .map(|()| format!("checkpoint `{n}` stored."))
                            .map_err(|e| e.to_string())
                    }),
                    "restore" => need_name()
                        .and_then(|n| self.session.restore(&n).map_err(|e| e.to_string())),
                    other => Err(format!(
                        "unknown history action `{other}`. Hint: use undo, checkpoint or restore."
                    )),
                }))
            }
            "inspect" => {
                let part = string_arg(args, "part", name)?;
                let select = string_arg(args, "select", name)?;
                Ok(text(self.session.model().ok_or_else(no_model).and_then(
                    |model| {
                        crate::inspect_part(self.kernel, model, part.as_deref(), select.as_deref())
                    },
                )))
            }
            "export" => {
                let path = string_arg(args, "path", name)?;
                let view = string_arg(args, "view", name)?;
                let step_check = match args.get("step_check") {
                    None | Some(Value::Null) => true,
                    Some(Value::Bool(b)) => *b,
                    Some(other) => {
                        return Err((
                            INVALID_PARAMS,
                            format!(
                                "tool `{name}`: argument `step_check` must be a boolean, \
                                 got {other}."
                            ),
                        ))
                    }
                };
                let printer = string_arg(args, "printer", name)?;
                let process = string_arg(args, "process", name)?;
                let filaments = strings_arg(args, "filaments", name)?;
                let slicing = printer.is_some()
                    || process.is_some()
                    || !filaments.is_empty()
                    || path
                        .as_deref()
                        .is_some_and(|p| crate::slice::Output::of(Path::new(p)).is_ok());
                let tolerance = number_text(args, "tolerance", name)?;
                let angle = number_text(args, "angle", name)?;
                let unused = if tolerance.is_some() {
                    Some("tolerance")
                } else {
                    angle.is_some().then_some("angle")
                };
                if let Some(arg) = unused.filter(|_| slicing || path.is_none()) {
                    let what = if slicing {
                        "slicing (the slicer meshes the part at its default deflection)"
                    } else {
                        "the preview without a `path`"
                    };
                    return Ok(Err(format!(
                        "`{arg}` does not apply to {what}. It sets the mesh of a file export: \
                         give a `path` ending in .stl, .3mf, .glb or .png, or drop `{arg}`."
                    )));
                }
                if !slicing {
                    let mesh = crate::mesh_options(tolerance.as_deref(), angle.as_deref(), "");
                    return Ok(mesh.and_then(|mesh| {
                        self.export(path.as_deref(), view.as_deref(), step_check, mesh)
                    }));
                }
                let presets = crate::slice::Presets {
                    printer: printer.unwrap_or_default(),
                    process,
                    filaments,
                };
                Ok(self
                    .slice(path.as_deref(), &presets, limit)
                    .map(|t| vec![Output::Text(t)]))
            }
            "spec" => {
                let skill = string_arg(args, "skill", name)?;
                let file = string_arg(args, "file", name)?;
                let topic = match args.get("topic") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(t)) => {
                        let words: Vec<String> = t.split_whitespace().map(str::to_string).collect();
                        Some(if words.is_empty() {
                            vec![t.clone()]
                        } else {
                            words
                        })
                    }
                    Some(Value::Array(items)) if items.iter().all(Value::is_string) => Some(
                        items
                            .iter()
                            .filter_map(|i| i.as_str().map(str::to_string))
                            .collect(),
                    ),
                    Some(other) => {
                        return Err((
                            INVALID_PARAMS,
                            format!(
                                "tool `{name}`: argument `topic` must be a string or a list \
                                 of strings, got {other}."
                            ),
                        ))
                    }
                };
                Ok(text(match (skill, file) {
                    (None, None) => crate::spec_topics(&topic.unwrap_or_default()),
                    (None, Some(f)) => Err(format!(
                        "`file` `{f}` needs a `skill`. Hint: skills: {}.",
                        crate::skills::list()
                            .iter()
                            .map(|s| format!("`{}`", s.name))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )),
                    (Some(s), _) if topic.is_some() => Err(format!(
                        "`topic` reads the language reference, `skill` reads skill `{s}`. \
                         Hint: send only one of them."
                    )),
                    (Some(s), f) => crate::skills::file(&s, f.as_deref().unwrap_or("SKILL.md"))
                        .map(str::to_string),
                }))
            }
            _ => Err((
                INVALID_PARAMS,
                format!("unknown tool `{name}`. Tools: eval, history, inspect, export, spec."),
            )),
        }
    }

    fn export(
        &self,
        path: Option<&str>,
        view: Option<&str>,
        step_check: bool,
        mesh: crate::MeshOptions,
    ) -> Result<Vec<Output>, String> {
        let layout = crate::layout(view.unwrap_or("iso"))?;
        if let Some(p) = path {
            crate::check_mesh_format(Path::new(p), mesh)?;
        }
        let model = self.session.model().ok_or_else(no_model)?;
        let shape = model.result();
        match path {
            Some(p) => {
                let report =
                    crate::export_with(self.kernel, shape, Path::new(p), layout, step_check, mesh)?;
                Ok(vec![Output::Text(report)])
            }
            None => crate::preview(self.kernel, shape, layout)
                .map(|png| vec![Output::Image(png)])
                .map_err(|e| e.to_string()),
        }
    }

    /// Slices the result part into `path`, as `cad slice` does; the slicer gets `limit`.
    fn slice(
        &self,
        path: Option<&str>,
        presets: &crate::slice::Presets,
        limit: Duration,
    ) -> Result<String, String> {
        let path = path.ok_or_else(|| {
            "`printer` slices the result part and needs a `path` ending in .gcode.3mf, \
             .gcode or .bgcode."
                .to_string()
        })?;
        if presets.printer.is_empty() {
            return Err(format!(
                "slicing to `{path}` needs a `printer`: a system preset name of the slicer \
                 or a profile file."
            ));
        }
        let out = Path::new(path);
        crate::slice::Output::of(out)?;
        let model = self.session.model().ok_or_else(no_model)?;
        let slicer = crate::slice::find_installed()?;
        crate::slice::slice(self.kernel, model.result(), &slicer, presets, out, limit)
    }
}

/// Server instructions: the workflow and the skills, read with `spec` and `skill=<name>`.
fn instructions() -> String {
    let mut s = "cadai builds exact solid parts from a text model. Read the cadai-modeling \
        skill first (`spec` with `skill=cadai-modeling`); `spec` with `topic=<function>` gives \
        the reference of one function. Then `eval` the whole model; every eval replaces the \
        model and returns what changed. Skills (read with `spec` and `skill=<name>`; `file=<path>` for a file a skill \
        links):\n"
        .to_string();
    for k in crate::skills::list() {
        s.push_str(&format!("- {}: {}\n", k.name, k.description));
    }
    s
}

/// Adds the cache fields of a 2026-07-28 result. Skill content is compiled into the binary,
/// so it is the same for every client and changes only with a new build.
fn cacheable(mut result: Value) -> Value {
    result["resultType"] = json!("complete");
    result["ttlMs"] = json!(3_600_000);
    result["cacheScope"] = json!("public");
    result
}

/// The Skills extension entry of skill `name`: uri, frontmatter and the manifest of its files.
fn skill_entry(name: &str) -> Value {
    let frontmatter: serde_json::Map<String, Value> = crate::skills::frontmatter(name)
        .into_iter()
        .map(|(k, v)| (k.to_string(), json!(v)))
        .collect();
    let resources: Vec<Value> = crate::skills::files(name)
        .into_iter()
        .map(|(file, text)| {
            let digest: String = Sha256::digest(text.as_bytes())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            json!({
                "uri": format!("skill://{name}/{file}"),
                "digest": format!("sha256:{digest}"),
                "size": text.len(),
            })
        })
        .collect();
    json!({
        "uri": format!("skill://{name}/SKILL.md"),
        "frontmatter": frontmatter,
        "resources": resources,
    })
}

fn mime_type(uri: &str) -> &'static str {
    if uri.ends_with(".md") {
        "text/markdown"
    } else {
        "text/plain"
    }
}

/// The string `uri` parameter of `method`.
fn uri_param<'a>(params: &'a Value, method: &str) -> Result<&'a str, RpcError> {
    params.get("uri").and_then(Value::as_str).ok_or((
        INVALID_PARAMS,
        format!("{method} needs a string `uri`, e.g. `skill://cadai-modeling/SKILL.md`."),
    ))
}

fn unknown_skill_uri(uri: &str) -> String {
    let uris: Vec<String> = crate::skills::list()
        .iter()
        .map(|s| format!("`skill://{}/SKILL.md`", s.name))
        .collect();
    format!(
        "no skill file at `{uri}`. Hint: skills: {}; `skills/list` gives every file.",
        uris.join(", ")
    )
}

fn no_model() -> String {
    "no model is committed. Hint: call `eval` with a model first.".to_string()
}

fn missing(arg: &str, tool: &str) -> RpcError {
    (
        INVALID_PARAMS,
        format!("tool `{tool}` needs the string argument `{arg}`."),
    )
}

/// Optional string argument `arg`; a value of another type is a protocol error.
fn string_arg(args: &Value, arg: &str, tool: &str) -> Result<Option<String>, RpcError> {
    match args.get(arg) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(other) => Err((
            INVALID_PARAMS,
            format!("tool `{tool}`: argument `{arg}` must be a string, got {other}."),
        )),
    }
}

/// Optional number argument `arg` as text (a string passes as it is, for the caller to
/// parse); another type is a protocol error.
fn number_text(args: &Value, arg: &str, tool: &str) -> Result<Option<String>, RpcError> {
    match args.get(arg) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => Ok(Some(n.to_string())),
        Some(Value::String(s)) => Ok(Some(s.clone())),
        Some(other) => Err((
            INVALID_PARAMS,
            format!("tool `{tool}`: argument `{arg}` must be a number, got {other}."),
        )),
    }
}

/// Optional list-of-strings argument `arg` (empty if absent); another type is a protocol error.
fn strings_arg(args: &Value, arg: &str, tool: &str) -> Result<Vec<String>, RpcError> {
    let bad = |v: &Value| {
        (
            INVALID_PARAMS,
            format!("tool `{tool}`: argument `{arg}` must be a list of strings, got {v}."),
        )
    };
    match args.get(arg) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(v @ Value::Array(items)) => items
            .iter()
            .map(|i| i.as_str().map(str::to_string).ok_or_else(|| bad(v)))
            .collect(),
        Some(other) => Err(bad(other)),
    }
}

/// The optional `timeout` argument in seconds: a finite number above 0.
fn timeout_arg(args: &Value, tool: &str) -> Result<Option<Duration>, RpcError> {
    match args.get("timeout") {
        None | Some(Value::Null) => Ok(None),
        Some(v) => crate::parse_timeout(&v.to_string())
            .map(Some)
            .map_err(|e| (INVALID_PARAMS, format!("tool `{tool}`: argument {e}"))),
    }
}

fn content_json(out: Output) -> Value {
    match out {
        Output::Text(t) => json!({"type": "text", "text": t}),
        Output::Image(png) => json!({
            "type": "image",
            "mimeType": "image/png",
            "data": base64::engine::general_purpose::STANDARD.encode(png),
        }),
    }
}

fn error(id: Value, (code, message): RpcError) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn tools() -> Value {
    json!([
        {
            "name": "eval",
            "description": "Evaluate a whole .cad model (it replaces the current one). Returns \
                the observation: validity, volume, bbox, faces, edges, features, and what \
                changed. On error the model stays as it was; the error has line, col and a \
                hint. Read the cadai-modeling skill first (`spec` with `skill`).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": {"type": "string", "description": "The model source."},
                    "timeout": {"type": "number", "description": "Time limit in seconds (default 60)."},
                },
                "required": ["source"],
            },
        },
        {
            "name": "history",
            "description": "undo: step back one successful eval. checkpoint: store the \
                current model under `name`. restore: make the model stored under `name` \
                current again (undo reverts it).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": {"type": "string", "enum": ["undo", "checkpoint", "restore"]},
                    "name": {"type": "string", "description": "Checkpoint name."},
                },
                "required": ["action"],
            },
        },
        {
            "name": "inspect",
            "description": "List the faces and edges of a part (default: the result part): \
                kind, tags (the statements that made them), area or length, center, normal, \
                radius, axis. Use it to write selectors. `select` (a selector as written \
                after a part, e.g. faces(\">Z\")) lists only the picked ones, same ids.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "part": {"type": "string", "description": "Part name."},
                    "select": {"type": "string", "description": "Selector, e.g. edges(\"|Z\", min_x=10)."},
                },
            },
        },
        {
            "name": "export",
            "description": "Without `path`: return a PNG preview of the result part. With \
                `path`: write the result part; format from the extension (.step/.stp, .stl, \
                .3mf, .glb, .png). `view` for PNG: front, top, right, iso (default), sheet (all four). \
                A STEP file is re-read and compared with the part; `step_check: false` skips \
                that for very large parts. Mesh fineness (.stl, .3mf, .glb, .png): \
                `tolerance` (mm, largest distance mesh to surface; default 1e-3 of the bbox \
                diagonal) and `angle` (degrees, 0 < angle <= 90; default 17.19). \
                A `path` ending in .gcode.3mf, .gcode or .bgcode \
                with `printer` slices the part (as `cad slice`; see `cad help`) and reports \
                time, filament, layers, warnings.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": {"type": "string"},
                    "view": {"type": "string", "enum": ["front", "top", "right", "iso", "sheet"]},
                    "step_check": {"type": "boolean"},
                    "tolerance": {"type": "number", "description": "Mesh linear deflection, mm."},
                    "angle": {"type": "number", "description": "Mesh angular deflection, degrees."},
                    "printer": {"type": "string", "description": "Slicer system preset name or profile file."},
                    "process": {"type": "string"},
                    "filaments": {"type": "array", "items": {"type": "string"}},
                    "timeout": {"type": "number", "description": "Time limit in seconds (default 60)."},
                },
            },
        },
        {
            "name": "spec",
            "description": "Without arguments: the whole .cad language reference (grammar, \
                built-ins, selectors). With `topic`: parts of it, as `cad spec` (a function's \
                entry like `fillet`, or a section like `selectors`; a list or a \
                space-separated string for several). With `skill`: that skill's SKILL.md, \
                a step-by-step guide (skills are listed in the server instructions); add \
                `file` for a file the skill links.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "topic": {
                        "anyOf": [
                            {"type": "string"},
                            {"type": "array", "items": {"type": "string"}},
                        ],
                        "description": "Functions or sections of the reference, e.g. fillet, \"polyline sweep\", [\"selectors\", \"fillet\"].",
                    },
                    "skill": {"type": "string", "description": "Skill name, e.g. cadai-modeling."},
                    "file": {"type": "string", "description": "File of the skill, relative to it; default SKILL.md."},
                },
            },
        },
    ])
}
