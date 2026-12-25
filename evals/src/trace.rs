//! Per-session tool call traces of bench sessions (`bench/results/trace-<date>.json`).
//!
//! A trace lists, per tool call of the main agent, its kind, the size in chars of its input and
//! output, the cumulative input tokens of the API call after it, and for shell calls the kind of
//! every program of the command line, whether it failed, and for `cad` and failed build123d runs
//! the level and operation of each message (with a fixed cause key for fillet, chamfer,
//! polyline, polygon and boolean messages). It holds no command text, prompt or model source.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde_json::{json, Value};

/// Kinds whose output is documentation.
fn is_doc(kind: &str) -> bool {
    kind == "cad spec" || kind == "cad help" || kind.starts_with("cad skills")
}

/// Kinds that evaluate a model.
fn is_eval(kind: &str) -> bool {
    kind == "cad eval" || kind == "bench-python"
}

/// One tool call of a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Call {
    /// `cad eval`, `cad spec`, `cad skills show`, a program name (`cat`, `bench-python`), a tool
    /// name (`Read`, `Agent`), `file_change`, `web_search`, `mcp:<server>.<tool>`,
    /// `collab:<tool>`.
    pub kind: String,
    pub input_chars: usize,
    pub output_chars: usize,
    /// Session input tokens (cumulative, cache reads and writes included) through the first API
    /// call after this call. `None` when no call follows, or for Codex when its rollout does not
    /// join (`join_rollout`).
    pub input_tokens: Option<u64>,
    /// Shell calls: the kind of every simple command, in order (`command_programs`). `None`
    /// for other tools.
    pub programs: Option<Vec<String>>,
    /// Whether the call failed: Claude `tool_result.is_error`, Codex command exit code ≠ 0.
    /// `None` when the log does not tell it.
    pub failed: Option<bool>,
    /// cadai's own messages of a `cad` call (`cad_diagnostics`), or the exception class of a
    /// failed `bench-python` call (`python_diagnostic`). `None` for other calls and calls
    /// without output.
    pub diagnostics: Option<Vec<Diagnostic>>,
}

/// One message of a call, without its text: its level and the operation it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// `error` or `warning`.
    pub level: String,
    /// A built-in name, an operator, `syntax`, `unknown-name`, a Python exception class or
    /// `other`.
    pub op: String,
    /// For `fillet`, `chamfer` and `max_fillet`: a key of [`fillet_causes`] or `other`; for
    /// `polyline` and `polygon`: a key of [`profile_causes`] or `other`; for `+`, `-`, `&`,
    /// `union`, `difference` and `intersection`: a key of [`boolean_causes`] or `other`.
    pub cause: Option<String>,
    /// For cause `other` only: cadai's message with every user-controlled part replaced
    /// ([`message_template`]).
    pub template: Option<String>,
    /// For cause `edges-fail-alone` only: the sorted distinct kind words (`line`, `circle`,
    /// ...) of the edges the message lists as failing alone ([`fail_alone_class`]).
    pub edge_kinds: Option<Vec<String>>,
    /// For cause `edges-fail-alone` only: the largest working radius / the requested size,
    /// as a bucket `none`, `lt-0.5`, `0.5-0.9` or `ge-0.9`; `None` when the message lacks a
    /// number ([`fail_alone_class`]).
    pub radius_ratio: Option<String>,
}

impl Diagnostic {
    pub fn new(level: &str, op: &str) -> Diagnostic {
        Diagnostic {
            level: level.to_owned(),
            op: op.to_owned(),
            cause: None,
            template: None,
            edge_kinds: None,
            radius_ratio: None,
        }
    }

    pub fn with_cause(level: &str, op: &str, cause: &str) -> Diagnostic {
        Diagnostic {
            cause: Some(cause.to_owned()),
            ..Diagnostic::new(level, op)
        }
    }

    /// A diagnostic with cause `other` and its message template.
    pub fn with_template(level: &str, op: &str, template: &str) -> Diagnostic {
        Diagnostic {
            template: Some(template.to_owned()),
            ..Diagnostic::with_cause(level, op, "other")
        }
    }
}

/// The template of a message: the text before ` Hint: `, with every backticked span replaced
/// by `` `_` ``, every `[...]` and `(...)` group by `[_]` / `(_)`, every number by `#`, cut to
/// at most 200 chars.
/// An unclosed backtick or group hides the rest of the message.
pub fn message_template(message: &str) -> String {
    let message = message.split_once(" Hint: ").map_or(message, |(m, _)| m);
    let mut out = String::new();
    let mut chars = message.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '`' => {
                out.push_str("`_`");
                for c in chars.by_ref() {
                    if c == '`' {
                        break;
                    }
                }
            }
            '[' | '(' => {
                out.push_str(if c == '[' { "[_]" } else { "(_)" });
                let mut depth = 1;
                for c in chars.by_ref() {
                    match c {
                        '[' | '(' => depth += 1,
                        ']' | ')' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        break;
                    }
                }
            }
            c if c.is_ascii_digit() => {
                out.push('#');
                while chars.next_if(|c| c.is_ascii_digit()).is_some() {}
                // A decimal point counts with the number only when digits follow it.
                let mut ahead = chars.clone();
                if ahead.next() == Some('.') && ahead.peek().is_some_and(|c| c.is_ascii_digit()) {
                    chars.next();
                    while chars.next_if(|c| c.is_ascii_digit()).is_some() {}
                }
            }
            c => out.push(c),
        }
    }
    out.chars().take(200).collect()
}

/// Calls per message template of `other` diagnostics over trace files:
/// `{backend: {"<level> <op>/other: <template>": calls}}`. A call counts once per key.
/// Diagnostics without `template` (other causes, older traces) count nowhere.
pub fn template_summary(traces: &[Value]) -> Result<Value, String> {
    let mut totals: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for (t, trace) in traces.iter().enumerate() {
        let sessions = trace["sessions"]
            .as_array()
            .ok_or_else(|| format!("trace {}: expected a `sessions` array", t + 1))?;
        for (s, session) in sessions.iter().enumerate() {
            let at = |what: &str| format!("trace {} session {}: expected {what}", t + 1, s + 1);
            let backend = session["backend"].as_str().ok_or_else(|| at("`backend`"))?;
            let calls = session["calls"]
                .as_array()
                .ok_or_else(|| at("a `calls` array"))?;
            let counts = totals.entry(backend.to_owned()).or_default();
            for (c, call) in calls.iter().enumerate() {
                let shape = || {
                    at(&format!(
                        "`diagnostics` with string `level`, `op`, `template` in call {}",
                        c + 1
                    ))
                };
                let items = match &call["diagnostics"] {
                    Value::Null => continue,
                    Value::Array(items) => items,
                    _ => return Err(shape()),
                };
                let mut seen = HashSet::new();
                for item in items {
                    let template = match &item["template"] {
                        Value::Null => continue,
                        Value::String(template) => template,
                        _ => return Err(shape()),
                    };
                    let (Some(level), Some(op)) = (item["level"].as_str(), item["op"].as_str())
                    else {
                        return Err(shape());
                    };
                    let key = format!("{level} {op}/other: {template}");
                    if seen.insert(key.clone()) {
                        *counts.entry(key).or_default() += 1;
                    }
                }
            }
        }
    }
    Ok(json!(totals))
}

/// The template summary as a Markdown table, one row per backend and template, most calls
/// first, ties by template.
pub fn template_markdown(summary: &Value) -> String {
    let mut rows: Vec<(&str, &str, u64)> = summary
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(backend, counts)| {
            counts
                .as_object()
                .into_iter()
                .flatten()
                .map(move |(key, n)| (backend.as_str(), key.as_str(), n.as_u64().unwrap_or(0)))
        })
        .collect();
    rows.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(b.0)).then(a.1.cmp(b.1)));
    let mut out = String::from("| backend | calls | diagnostic template |\n|---|---|---|\n");
    for (backend, key, n) in rows {
        out.push_str(&format!(
            "| {backend} | {n} | {} |\n",
            key.replace('|', "\\|")
        ));
    }
    out
}

/// The geometry class of an `edges-fail-alone` message: its edge kinds and radius ratio
/// bucket (see [`Diagnostic::edge_kinds`], [`Diagnostic::radius_ratio`]).
///
/// The requested size `<n>` follows `fail with <size name> ` in the message. The kinds come
/// from the list of the edges that fail alone (the list of edges that work with their
/// neighbours is not read): `Failing edges: <count> edge(s) [<items>]`, at the end of the
/// message or of the hint; in older messages the list right after `these fail with <size>
/// <n>: `. Of each item, the first word counts when it is an edge kind word followed by ` (`;
/// tag words and `and N more` are skipped. The ratio is the number after `largest radius that
/// works here: R≈` over `<n>`; `none` when cadai found no working radius.
pub fn fail_alone_class(text: &str) -> (Option<Vec<String>>, Option<String>) {
    const KINDS: [&str; 5] = ["line", "circle", "ellipse", "spline", "other"];
    const HEAD: &str = "fail with ";
    const LIST: &str = "Failing edges: ";
    let message = text.split_once(" Hint: ").map_or(text, |(m, _)| m);
    let Some(at) = message.find(HEAD) else {
        return (None, None);
    };
    let rest = &message[at + HEAD.len()..];
    // `<size name> <n>` and, in older messages, `: <count> edge(s) [<items>]`
    let number = rest.split(' ').nth(1).unwrap_or_default();
    let requested = number
        .trim_end_matches(['.', ':', ','])
        .parse::<f64>()
        .ok()
        .filter(|n| *n > 0.0);
    let list = if number.ends_with(':') {
        Some(rest)
    } else {
        text.find(LIST).map(|i| &text[i + LIST.len()..])
    };
    let items = list.and_then(|l| l.split_once('[')).map(|(_, list)| {
        let mut depth = 0;
        let end = list
            .char_indices()
            .find(|&(_, c)| {
                match c {
                    '[' | '(' => depth += 1,
                    ']' | ')' => depth -= 1,
                    _ => {}
                }
                depth < 0
            })
            .map_or(list.len(), |(i, _)| i);
        &list[..end]
    });
    let edge_kinds = items.map(|items| {
        let kinds: BTreeSet<&str> = items
            .split(", ")
            .filter_map(|item| {
                let (word, after) = item.split_once(' ')?;
                (KINDS.contains(&word) && after.starts_with('(')).then_some(word)
            })
            .collect();
        kinds.into_iter().map(str::to_owned).collect()
    });
    let largest = message
        .rfind("largest radius that works here: R≈")
        .map(|at| &message[at + "largest radius that works here: R≈".len()..])
        .and_then(|s| {
            let end = s
                .find(|c: char| !(c.is_ascii_digit() || c == '.'))
                .unwrap_or(s.len());
            s[..end].trim_end_matches('.').parse::<f64>().ok()
        });
    let radius_ratio = if message.contains("could not find a radius that works here") {
        Some("none")
    } else {
        match (largest, requested) {
            (Some(l), Some(r)) => Some(match l / r {
                x if x < 0.5 => "lt-0.5",
                x if x < 0.9 => "0.5-0.9",
                _ => "ge-0.9",
            }),
            _ => None,
        }
    };
    (edge_kinds, radius_ratio.map(str::to_owned))
}

/// Calls of `edges-fail-alone` diagnostics per geometry class over trace files:
/// `{backend: {"<kinds> <ratio>": calls}}`, kinds joined by `+`, `-` for a missing key (older
/// traces, no ratio). A call counts once per key.
pub fn fail_alone_summary(traces: &[Value]) -> Result<Value, String> {
    let mut totals: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for (t, trace) in traces.iter().enumerate() {
        let sessions = trace["sessions"]
            .as_array()
            .ok_or_else(|| format!("trace {}: expected a `sessions` array", t + 1))?;
        for (s, session) in sessions.iter().enumerate() {
            let at = |what: &str| format!("trace {} session {}: expected {what}", t + 1, s + 1);
            let backend = session["backend"].as_str().ok_or_else(|| at("`backend`"))?;
            let calls = session["calls"]
                .as_array()
                .ok_or_else(|| at("a `calls` array"))?;
            let counts = totals.entry(backend.to_owned()).or_default();
            for (c, call) in calls.iter().enumerate() {
                let shape = || {
                    at(&format!(
                        "`diagnostics` with string-list `edge_kinds` and string \
                         `radius_ratio` in call {}",
                        c + 1
                    ))
                };
                let items = match &call["diagnostics"] {
                    Value::Null => continue,
                    Value::Array(items) => items,
                    _ => return Err(shape()),
                };
                let mut seen = HashSet::new();
                for item in items {
                    if item["cause"].as_str() != Some("edges-fail-alone") {
                        continue;
                    }
                    let kinds = match &item["edge_kinds"] {
                        Value::Null => "-".to_owned(),
                        Value::Array(words) => words
                            .iter()
                            .map(|w| w.as_str().map(str::to_owned).ok_or_else(shape))
                            .collect::<Result<Vec<_>, _>>()?
                            .join("+"),
                        _ => return Err(shape()),
                    };
                    let ratio = match &item["radius_ratio"] {
                        Value::Null => "-",
                        Value::String(ratio) => ratio,
                        _ => return Err(shape()),
                    };
                    let key = format!("{kinds} {ratio}");
                    if seen.insert(key.clone()) {
                        *counts.entry(key).or_default() += 1;
                    }
                }
            }
        }
    }
    totals.retain(|_, counts| !counts.is_empty());
    Ok(json!(totals))
}

/// The `edges-fail-alone` summary as a Markdown table, one row per backend and class, most
/// calls first, ties by backend and class.
pub fn fail_alone_markdown(summary: &Value) -> String {
    let mut rows: Vec<(&str, &str, u64)> = summary
        .as_object()
        .into_iter()
        .flatten()
        .flat_map(|(backend, counts)| {
            counts
                .as_object()
                .into_iter()
                .flatten()
                .map(move |(key, n)| (backend.as_str(), key.as_str(), n.as_u64().unwrap_or(0)))
        })
        .collect();
    rows.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(b.0)).then(a.1.cmp(b.1)));
    let mut out =
        String::from("| backend | calls | edge kinds | radius ratio |\n|---|---|---|---|\n");
    for (backend, key, n) in rows {
        let (kinds, ratio) = key.split_once(' ').unwrap_or((key, "-"));
        out.push_str(&format!("| {backend} | {n} | {kinds} | {ratio} |\n"));
    }
    out
}

/// Operations whose messages get a cause from [`CAUSES`].
const CAUSE_OPS: [&str; 3] = ["fillet", "chamfer", "max_fillet"];

/// Cause keys of fillet, chamfer and `max_fillet` messages, in match order, each with fixed
/// phrases of cadai's message texts (`crates/cad-lang/src/eval.rs`, the kernel's
/// `edge_feature`). The first key with a phrase in the message wins; no match gives `other`.
const CAUSES: [(&str, &[&str]); 23] = [
    // A deadline can end any branch.
    ("timeout", &["the kernel did not finish `"]),
    ("no-sharp-edge", &["and no edge with a corner to"]),
    ("contact-at-earlier-round", &["There a face that"]),
    (
        "junction-at-earlier-round",
        &["run into a tangent junction at the end of a face that"],
    ),
    (
        "later-solid-contact",
        &["tangent contact of a solid added after an earlier round"],
    ),
    ("tangent-contact", &["two faces touch with the same normal"]),
    (
        "flush-cut-junction",
        &["a cut face lies on the same plane as an outer face"],
    ),
    (
        "tangent-junction",
        &["a convex edge continues smoothly into a concave edge"],
    ),
    ("sliver-from-round", &["a round becomes this narrow"]),
    (
        "sliver-from-cut",
        &["Such a strip is left where a cut wall passes"],
    ),
    (
        "face-two-radii-wide",
        &["the two rounds would use up the whole face between them"],
    ),
    (
        "overlapping-rounds",
        &["each edge works alone, but the edges"],
    ),
    ("mixed-convexity", &["cannot change from concave to convex"]),
    ("narrow-side-face", &["and runs off its far edge"]),
    (
        "end-wall",
        &["the selected edges are open chains, and each"],
    ),
    (
        "shallow-kink",
        &["the selected edges cross a shallow convex"],
    ),
    ("fail-together", &["the edges fail only all together"]),
    ("narrow-end-face", &[": they end on "]),
    (
        "edges-fail-alone",
        &["Tried alone and with the selected edges they meet"],
    ),
    ("no-radius", &[": no radius from "]),
    ("bad-tol", &["is not a positive length", "is finer than"]),
    (
        "faulty-contours",
        &["OCCT names the contours where the fillet failed"],
    ),
    ("kernel", &["OCCT raised "]),
];

/// The cause keys of fillet, chamfer and `max_fillet` messages, in match order.
pub fn fillet_causes() -> Vec<&'static str> {
    CAUSES.iter().map(|(key, _)| *key).collect()
}

/// Operations whose messages get a cause from [`PROFILE_CAUSES`].
const PROFILE_OPS: [&str; 2] = ["polyline", "polygon"];

/// Cause keys of `polyline` and `polygon` messages, in match order, each with fixed phrases of
/// cadai's message texts (`crates/cad-lang/src/eval.rs`, the kernel's `make_profile`). The
/// first key with a phrase in the message wins; no match gives `other`.
const PROFILE_CAUSES: [(&str, &[&str]); 11] = [
    ("crosses-itself", &["the profile path crosses itself"]),
    ("touches-itself", &["the path touches itself"]),
    (
        "no-area",
        &[
            "all points of the path lie on one line",
            "the profile has zero area",
        ],
    ),
    (
        "too-few-points",
        &[
            "needs at least 3 points",
            "a closed profile needs at least 2",
        ],
    ),
    ("starts-with-arc", &["path starts with"]),
    (
        "point-3d",
        &["draws a 2D profile; it got", "must have 2 numbers [x, y]"],
    ),
    ("straight-sides-only", &["has straight sides only"]),
    ("repeated-point", &["starts and ends at the same point"]),
    ("straight-arc", &["has its three points on a line"]),
    ("unknown-argument", &["has no argument `"]),
    ("too-many-arguments", &["takes at most"]),
];

/// The cause keys of `polyline` and `polygon` messages, in match order.
pub fn profile_causes() -> Vec<&'static str> {
    PROFILE_CAUSES.iter().map(|(key, _)| *key).collect()
}

/// Operations whose messages get a cause from [`BOOLEAN_CAUSES`].
const BOOLEAN_OPS: [&str; 6] = ["+", "-", "&", "union", "difference", "intersection"];

/// Cause keys of boolean messages, in match order, each with fixed phrases of cadai's message
/// texts (`crates/cad-lang/src/eval.rs`: `check_union`, `check_cut`, `check_intersection`,
/// `connected_union`, `not_split`, `difference_result`; the kernel's `boolean`). The first key
/// with a phrase in the message wins; no match gives `other`.
const BOOLEAN_CAUSES: [(&str, &[&str]); 8] = [
    // A deadline can end any boolean.
    ("timeout", &["the kernel did not finish `"]),
    // Before `removes-nothing`: one of its texts says "it removed nothing from".
    ("wrong-solid", &["gives a wrong solid"]),
    // Before `separate-solids`: its text says "into N separate solids".
    ("splits-part", &["splits the part into"]),
    ("separate-solids", &[" separate solids: "]),
    (
        "removes-nothing",
        &["removes nothing from", "removed nothing from"],
    ),
    ("adds-nothing", &["adds nothing: "]),
    ("empty-result", &["the result is empty (no solid)"]),
    (
        "kernel",
        &[
            "OCCT raised ",
            "fails BRepCheck_Analyzer",
            "OCCT returned no shape",
            "validity check of the result failed",
        ],
    ),
];

/// The cause keys of boolean messages (`+`, `-`, `&`, `union`, `difference`,
/// `intersection`), in match order.
pub fn boolean_causes() -> Vec<&'static str> {
    BOOLEAN_CAUSES.iter().map(|(key, _)| *key).collect()
}

/// The cause of a message of `op`: the first key of its allowlist ([`CAUSES`] for
/// [`CAUSE_OPS`], [`PROFILE_CAUSES`] for [`PROFILE_OPS`], [`BOOLEAN_CAUSES`] for
/// [`BOOLEAN_OPS`]) whose phrases occur in the message (the text before ` Hint: `), else
/// `other`. `None` for other ops.
fn message_cause(op: &str, message: &str) -> Option<&'static str> {
    let causes: &[(&str, &[&str])] = if CAUSE_OPS.contains(&op) {
        &CAUSES
    } else if PROFILE_OPS.contains(&op) {
        &PROFILE_CAUSES
    } else if BOOLEAN_OPS.contains(&op) {
        &BOOLEAN_CAUSES
    } else {
        return None;
    };
    let message = message.split_once(" Hint: ").map_or(message, |(m, _)| m);
    let key = causes
        .iter()
        .find(|(_, phrases)| phrases.iter().any(|p| message.contains(p)))
        .map_or("other", |(key, _)| key);
    Some(key)
}

impl Call {
    pub fn to_json(&self) -> Value {
        let mut value = json!({
            "kind": self.kind,
            "input_chars": self.input_chars,
            "output_chars": self.output_chars,
            "input_tokens": self.input_tokens,
        });
        if let Some(programs) = &self.programs {
            value["programs"] = json!(programs);
        }
        if let Some(failed) = self.failed {
            value["failed"] = json!(failed);
        }
        if let Some(diagnostics) = &self.diagnostics {
            value["diagnostics"] = diagnostics
                .iter()
                .map(|d| {
                    let mut item = json!({"level": d.level, "op": d.op});
                    if let Some(cause) = &d.cause {
                        item["cause"] = json!(cause);
                    }
                    if let Some(template) = &d.template {
                        item["template"] = json!(template);
                    }
                    if let Some(kinds) = &d.edge_kinds {
                        item["edge_kinds"] = json!(kinds);
                    }
                    if let Some(ratio) = &d.radius_ratio {
                        item["radius_ratio"] = json!(ratio);
                    }
                    item
                })
                .collect();
        }
        value
    }
}

/// The language reference; its built-ins comment names the operations a message can name.
const GRAMMAR: &str = include_str!("../../grammar/cad.ebnf");

/// Operators cadai names in messages (`-` (difference) in ...).
const OPERATORS: [&str; 6] = ["+", "-", "&", "*", "/", "**"];

/// Words that start a parser or lexer message.
const SYNTAX_STARTS: [&str; 4] = ["expected", "unexpected", "unterminated", "malformed"];

fn is_identifier(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Built-in names of the language, lower-case: in the built-ins comment of `grammar/cad.ebnf`,
/// every identifier right before `(` and the aliases in `[a, b]` right after a signature's `)`.
fn builtin_names() -> &'static HashSet<String> {
    static NAMES: OnceLock<HashSet<String>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let start = GRAMMAR.find("(* Built-ins").unwrap_or(GRAMMAR.len());
        let section = &GRAMMAR[start..];
        let section = &section[..section.find("*)").unwrap_or(section.len())];
        let bytes = section.as_bytes();
        let mut names = HashSet::new();
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            if b.is_ascii_alphabetic() || b == b'_' {
                let begin = i;
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                if bytes.get(i) == Some(&b'(') {
                    names.insert(section[begin..i].to_lowercase());
                }
                continue;
            }
            if b.is_ascii_digit() {
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                    i += 1;
                }
                continue;
            }
            if b == b')' {
                let rest = &section[i + 1..];
                // The list may wrap to the next line (`pattern_circular`).
                let list = rest.trim_start_matches([' ', '\n']);
                if list.len() < rest.len() && list.starts_with('[') {
                    if let Some(end) = list.find(']') {
                        let items: Vec<&str> = list[1..end].split(',').map(str::trim).collect();
                        if items.iter().all(|s| is_identifier(s)) {
                            names.extend(items.iter().map(|s| s.to_lowercase()));
                        }
                    }
                }
            }
            i += 1;
        }
        names
    })
}

/// The message after a `line L, col C: ` location, else the whole text.
fn message_text(text: &str) -> &str {
    let mut from = 0;
    while let Some(at) = text[from..].find("line ") {
        let rest = &text[from + at + "line ".len()..];
        let digits = |s: &str| s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let n = digits(rest);
        if n > 0 {
            if let Some(after) = rest[n..].strip_prefix(", col ") {
                let m = digits(after);
                if let Some(message) = after[m..].strip_prefix(": ").filter(|_| m > 0) {
                    return message;
                }
            }
        }
        from += at + "line ".len();
    }
    text.trim_start()
}

/// The operation a cadai message names: `syntax`, `unknown-name`, the first backticked word
/// when it is an operator or a built-in name, else `other`.
fn message_op(message: &str) -> String {
    if SYNTAX_STARTS.iter().any(|s| message.starts_with(s)) {
        return "syntax".into();
    }
    if message.starts_with("unknown function") || message.starts_with("unknown name") {
        return "unknown-name".into();
    }
    let word = message
        .split_once('`')
        .and_then(|(_, rest)| rest.split_once('`'))
        .map(|(word, _)| word);
    match word {
        Some(w) if OPERATORS.contains(&w) => w.into(),
        Some(w) => {
            let name = w
                .trim_end_matches("(...)")
                .trim_end_matches('(')
                .to_lowercase();
            if builtin_names().contains(&name) {
                name
            } else {
                "other".into()
            }
        }
        None => "other".into(),
    }
}

/// Diagnostics of a `cad` call's output: one per line that starts with `cad:` (error) or
/// `warning:` (warning), in order. Only the level, the operation (`message_op`) and, for the
/// ops of [`CAUSE_OPS`], [`PROFILE_OPS`] and [`BOOLEAN_OPS`], the cause key (`message_cause`) are kept; for
/// cause `other`, also the message template (`message_template`).
pub fn cad_diagnostics(output: &str) -> Vec<Diagnostic> {
    output
        .lines()
        .filter_map(|line| {
            let (level, rest) = match (line.strip_prefix("cad:"), line.strip_prefix("warning:")) {
                (Some(rest), _) => ("error", rest),
                (_, Some(rest)) => ("warning", rest),
                _ => return None,
            };
            let message = message_text(rest);
            let op = message_op(message);
            Some(match message_cause(&op, message) {
                Some("other") => Diagnostic::with_template(level, &op, &message_template(message)),
                Some("edges-fail-alone") => {
                    let (edge_kinds, radius_ratio) = fail_alone_class(message);
                    Diagnostic {
                        edge_kinds,
                        radius_ratio,
                        ..Diagnostic::with_cause(level, &op, "edges-fail-alone")
                    }
                }
                Some(cause) => Diagnostic::with_cause(level, &op, cause),
                None => Diagnostic::new(level, &op),
            })
        })
        .collect()
}

/// A Python exception class name as allowed in a trace.
fn is_exception_class(s: &str) -> bool {
    let named = s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
    named
        && ["Error", "Exception", "Failure", "NotDone"]
            .iter()
            .any(|end| s.ends_with(end))
}

/// Diagnostic of a failed `bench-python` call: the exception class of the last traceback (its
/// first unindented line after the `Traceback` header, up to `:`), or `other` when there is no
/// traceback or the class is not an allowed name (`is_exception_class`).
pub fn python_diagnostic(output: &str) -> Diagnostic {
    let class = output
        .rfind("Traceback (most recent call last):")
        .and_then(|at| {
            output[at..]
                .lines()
                .skip(1)
                .find(|l| !l.is_empty() && !l.starts_with(char::is_whitespace))
        })
        .map(|line| line.split(':').next().unwrap_or_default().trim())
        .filter(|class| is_exception_class(class));
    Diagnostic::new("error", class.unwrap_or("other"))
}

/// A program that runs the `cad` CLI (`cad`, `cad eval`, `cad eval>.txt`).
fn is_cad(program: &str) -> bool {
    program == "cad" || program.starts_with("cad ") || program.starts_with("cad>")
}

/// Diagnostics of a shell call with `programs` and the given output: cadai's messages for a
/// `cad` call, the exception class for a failed `bench-python` call, else `None`.
fn diagnose(programs: &[String], failed: Option<bool>, output: &str) -> Option<Vec<Diagnostic>> {
    if programs.iter().any(|p| is_cad(p)) {
        Some(cad_diagnostics(output))
    } else if failed == Some(true) && programs.iter().any(|p| p.starts_with("bench-python")) {
        Some(vec![python_diagnostic(output)])
    } else {
        None
    }
}

/// Per-backend failed calls and calls per diagnostic over trace files:
/// `{backend: {failed, diagnostics: {"<level> <op>[/<cause>]": calls}}}`. A call counts once
/// per distinct key. Calls without `failed` or `diagnostics` (older traces) count nowhere;
/// diagnostics without `cause` (older traces, other ops) count as `<level> <op>`.
pub fn diagnostic_summary(traces: &[Value]) -> Result<Value, String> {
    let mut totals: BTreeMap<String, (u64, BTreeMap<String, u64>)> = BTreeMap::new();
    for (t, trace) in traces.iter().enumerate() {
        let sessions = trace["sessions"]
            .as_array()
            .ok_or_else(|| format!("trace {}: expected a `sessions` array", t + 1))?;
        for (s, session) in sessions.iter().enumerate() {
            let at = |what: &str| format!("trace {} session {}: expected {what}", t + 1, s + 1);
            let backend = session["backend"].as_str().ok_or_else(|| at("`backend`"))?;
            let calls = session["calls"]
                .as_array()
                .ok_or_else(|| at("a `calls` array"))?;
            let (failed, counts) = totals.entry(backend.to_owned()).or_default();
            for (c, call) in calls.iter().enumerate() {
                let at = |what: &str| at(&format!("{what} in call {}", c + 1));
                match &call["failed"] {
                    Value::Null => {}
                    Value::Bool(f) => *failed += u64::from(*f),
                    _ => return Err(at("a boolean `failed`")),
                }
                let shape = || at("`diagnostics` as a list of {level, op, cause?} strings");
                let items = match &call["diagnostics"] {
                    Value::Null => continue,
                    Value::Array(items) => items,
                    _ => return Err(shape()),
                };
                let mut seen = HashSet::new();
                for item in items {
                    let (Some(level), Some(op)) = (item["level"].as_str(), item["op"].as_str())
                    else {
                        return Err(shape());
                    };
                    let key = match &item["cause"] {
                        Value::Null => format!("{level} {op}"),
                        Value::String(cause) => format!("{level} {op}/{cause}"),
                        _ => return Err(shape()),
                    };
                    if seen.insert(key.clone()) {
                        *counts.entry(key).or_default() += 1;
                    }
                }
            }
        }
    }
    Ok(Value::Object(
        totals
            .into_iter()
            .map(|(backend, (failed, counts))| {
                (backend, json!({"failed": failed, "diagnostics": counts}))
            })
            .collect(),
    ))
}

/// The diagnostic summary as a Markdown table, one row per backend; diagnostics with the most
/// calls first, ties by name.
pub fn diagnostic_markdown(summary: &Value) -> String {
    let mut out =
        String::from("| backend | failed calls | calls per diagnostic |\n|---|---|---|\n");
    if let Some(backends) = summary.as_object() {
        for (backend, sums) in backends {
            let mut counts: Vec<(&String, u64)> = sums["diagnostics"]
                .as_object()
                .map(|d| {
                    d.iter()
                        .map(|(k, v)| (k, v.as_u64().unwrap_or(0)))
                        .collect()
                })
                .unwrap_or_default();
            counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            let cells: Vec<String> = counts.iter().map(|(k, n)| format!("{k} {n}")).collect();
            out.push_str(&format!(
                "| {backend} | {} | {} |\n",
                sums["failed"],
                cells.join(", ")
            ));
        }
    }
    out
}

#[derive(Debug, PartialEq)]
enum Token {
    Word(String),
    /// `&&`, `||`, `|`, `;`, `&` or a newline: a segment boundary.
    Op,
    /// A redirect operator with its fd prefix (`>`, `>>`, `2>`, `>&`, `&>`, `<`, `<<`, `<<<`);
    /// the next word is its target.
    Redirect(String),
}

/// Ends the current word. The word after `<<` is a heredoc delimiter: it is also queued, so the
/// body after the next newline is skipped.
fn end_word(
    word: &mut Option<String>,
    delimiter: &mut Option<bool>,
    heredocs: &mut Vec<(String, bool)>,
    out: &mut Vec<Token>,
) {
    if let Some(w) = word.take() {
        if let Some(strip_tabs) = delimiter.take() {
            heredocs.push((w.clone(), strip_tabs));
        }
        out.push(Token::Word(w));
    }
}

/// Shell-like tokens: single quotes are literal, double quotes and a backslash escape the next
/// char, adjacent quoted parts join into one word. Operators and redirects count only outside
/// quotes. Heredoc bodies (`<<EOF`, `<<-EOF`), `#` comments and backslash-newlines are skipped.
fn tokens(script: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let mut word: Option<String> = None;
    // `Some(strip_tabs)`: the next word is a heredoc delimiter (`<<-` strips leading tabs).
    let mut delimiter: Option<bool> = None;
    // Heredocs whose bodies start after the next newline.
    let mut heredocs: Vec<(String, bool)> = Vec::new();
    let mut chars = script.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                let w = word.get_or_insert_with(String::new);
                for c in chars.by_ref() {
                    if c == '\'' {
                        break;
                    }
                    w.push(c);
                }
            }
            '"' => {
                let w = word.get_or_insert_with(String::new);
                while let Some(c) = chars.next() {
                    match c {
                        '"' => break,
                        '\\' => w.extend(chars.next()),
                        c => w.push(c),
                    }
                }
            }
            // A line continuation joins the lines: no char, no word boundary.
            '\\' if chars.peek() == Some(&'\n') => {
                chars.next();
            }
            '\\' => word.get_or_insert_with(String::new).extend(chars.next()),
            // A comment starts at a `#` that begins a word and ends before the newline.
            '#' if word.is_none() => while chars.next_if(|&c| c != '\n').is_some() {},
            '>' | '<' => {
                // A word of digits right before the operator is its fd (`2>`).
                let mut op = match &word {
                    Some(w) if w.chars().all(|c| c.is_ascii_digit()) => word.take().unwrap(),
                    _ => {
                        end_word(&mut word, &mut delimiter, &mut heredocs, &mut out);
                        String::new()
                    }
                };
                op.push(c);
                if c == '<' && chars.peek() == Some(&'<') {
                    op.push(chars.next().unwrap());
                    if chars.peek() == Some(&'<') {
                        op.push(chars.next().unwrap());
                    } else {
                        let strip_tabs = chars.next_if_eq(&'-').is_some();
                        delimiter = Some(strip_tabs);
                    }
                } else {
                    op.extend(chars.next_if(|&n| n == c || n == '&' || n == '|'));
                }
                out.push(Token::Redirect(op));
            }
            '&' if chars.peek() == Some(&'>') => {
                end_word(&mut word, &mut delimiter, &mut heredocs, &mut out);
                let mut op = String::from("&>");
                chars.next();
                op.extend(chars.next_if_eq(&'>'));
                out.push(Token::Redirect(op));
            }
            '&' | '|' | ';' | '\n' => {
                end_word(&mut word, &mut delimiter, &mut heredocs, &mut out);
                if (c == '&' || c == '|') && chars.peek() == Some(&c) {
                    chars.next();
                }
                out.push(Token::Op);
                if c == '\n' {
                    for (end, strip_tabs) in heredocs.drain(..) {
                        loop {
                            let line: String = chars.by_ref().take_while(|&c| c != '\n').collect();
                            let line = if strip_tabs {
                                line.trim_start_matches('\t')
                            } else {
                                &line
                            };
                            if line == end || chars.peek().is_none() {
                                break;
                            }
                        }
                    }
                }
            }
            c if c.is_whitespace() => end_word(&mut word, &mut delimiter, &mut heredocs, &mut out),
            c => word.get_or_insert_with(String::new).push(c),
        }
    }
    end_word(&mut word, &mut delimiter, &mut heredocs, &mut out);
    out
}

fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// The script of a shell wrapper (`/bin/zsh -lc '<script>'`), else the command itself.
fn unwrap_shell(command: &str) -> String {
    let words: Vec<String> = tokens(command)
        .into_iter()
        .map_while(|t| match t {
            Token::Word(w) => Some(w),
            Token::Op | Token::Redirect(_) => None,
        })
        .collect();
    if let [shell, flag, script, ..] = words.as_slice() {
        let shell_name = basename(shell);
        if ["sh", "bash", "zsh"].contains(&shell_name)
            && flag.starts_with('-')
            && !flag.starts_with("--")
            && flag.contains('c')
        {
            return script.clone();
        }
    }
    command.to_owned()
}

/// The kind of a shell command: its program, or `cad <subcommand>` (`cad skills <action>`).
///
/// Shell wrappers (`zsh -lc '...'`) are unwrapped. Of the segments of `a && b | c`, the first
/// `cad` segment wins, else the first program that is not `cd`. `VAR=x` prefixes and program
/// paths are skipped.
pub fn command_kind(command: &str) -> String {
    let commands = simple_commands(command);
    if let Some(c) = commands.iter().find(|c| basename(&c.words[0]) == "cad") {
        return program_kind(&c.words);
    }
    commands
        .iter()
        .find(|c| basename(&c.words[0]) != "cd")
        .or(commands.first())
        .map(|c| program_kind(&c.words))
        .unwrap_or_default()
}

/// The kind of every simple command of a shell command line, in order: like `command_kind`
/// per command (`cd`, `pwd`, `cad eval`, ...). A command whose stdout goes to a file gets the
/// suffix `>.<ext>` (`cat>.cad`), or `>` when the file name has no extension of at most 5
/// letters and digits; no name or path is kept. `/dev/...` targets and fd redirects (`2>`,
/// `>&2`) are no writes. Heredoc bodies are skipped, quoted operators do not split.
pub fn command_programs(command: &str) -> Vec<String> {
    simple_commands(command)
        .iter()
        .map(|c| {
            let kind = program_kind(&c.words);
            match c.output.as_deref() {
                Some(target) if !target.starts_with("/dev/") => {
                    let ext = basename(target)
                        .rsplit_once('.')
                        .filter(|(stem, ext)| {
                            !stem.is_empty()
                                && (1..=5).contains(&ext.len())
                                && ext.chars().all(|c| c.is_ascii_alphanumeric())
                        })
                        .map(|(_, ext)| ext);
                    match ext {
                        Some(ext) => format!("{kind}>.{ext}"),
                        None => format!("{kind}>"),
                    }
                }
                _ => kind,
            }
        })
        .collect()
}

/// One simple command of a command line.
struct Simple {
    /// The program and its arguments, without `VAR=x` prefixes and redirects.
    words: Vec<String>,
    /// The last stdout redirect target (`>`, `>>`, `1>`, `&>`, `>|`).
    output: Option<String>,
}

/// The simple commands of a command line, unwrapped from a shell wrapper; commands without a
/// program (a lone redirect) are left out.
fn simple_commands(command: &str) -> Vec<Simple> {
    let mut commands = vec![Simple {
        words: Vec::new(),
        output: None,
    }];
    let mut tokens = tokens(&unwrap_shell(command)).into_iter().peekable();
    while let Some(token) = tokens.next() {
        let current = commands.last_mut().expect("one command");
        match token {
            Token::Word(w) => {
                let assignment = w.split_once('=').is_some_and(|(name, _)| {
                    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                });
                if !(assignment && current.words.is_empty()) {
                    current.words.push(w);
                }
            }
            Token::Op => commands.push(Simple {
                words: Vec::new(),
                output: None,
            }),
            Token::Redirect(op) => {
                let target = tokens.next_if(|t| matches!(t, Token::Word(_)));
                if let Some(Token::Word(target)) = target {
                    let stdout = [">", ">>", "1>", "1>>", "&>", "&>>", ">|", "1>|"];
                    if stdout.contains(&op.as_str()) {
                        current.output = Some(target);
                    }
                }
            }
        }
    }
    commands.retain(|c| !c.words.is_empty());
    commands
}

/// The kind of one program run: `cad <subcommand>` for `cad`, else the program's file name.
fn program_kind(words: &[String]) -> String {
    match basename(&words[0]) {
        "cad" => cad_kind(&words[1..]),
        name => name.to_owned(),
    }
}

/// Subcommands of the `cad` CLI (`crates/cad-cli/src/lib.rs`).
const CAD_COMMANDS: [&str; 7] = ["eval", "export", "help", "inspect", "mcp", "skills", "spec"];

/// Kind of a `cad` call from its arguments. `--timeout <secs>` is skipped, `--help`/`-h` are
/// `cad help`. A word that is no subcommand (or `skills` action) becomes `?`, so no file or
/// skill name reaches the published trace.
fn cad_kind(args: &[String]) -> String {
    let mut words = Vec::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--timeout" => {
                iter.next();
            }
            "--help" | "-h" => words.push("help"),
            a if a.starts_with('-') => {}
            a => words.push(a),
        }
    }
    match words.as_slice() {
        [] => "cad".into(),
        ["skills", action, ..] if ["list", "show"].contains(action) => {
            format!("cad skills {action}")
        }
        ["skills", _, ..] => "cad skills ?".into(),
        [sub, ..] if CAD_COMMANDS.contains(sub) => format!("cad {sub}"),
        _ => "cad ?".into(),
    }
}

fn chars(s: &str) -> usize {
    s.chars().count()
}

/// Chars of a JSON value: a string's text, nothing for null, else its compact JSON.
fn json_chars(value: &Value) -> usize {
    match value {
        Value::Null => 0,
        Value::String(s) => chars(s),
        v => chars(&v.to_string()),
    }
}

/// Text of a Claude `tool_result` content: a string, or its text blocks one per line.
fn result_text(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(blocks) => blocks
            .iter()
            .filter(|b| b["type"] == "text")
            .filter_map(|b| b["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Chars of a Claude `tool_result` content: a string, or the text of its blocks.
fn result_chars(content: &Value) -> usize {
    match content {
        Value::Array(blocks) => blocks
            .iter()
            .map(|b| match b["text"].as_str() {
                Some(text) if b["type"] == "text" => chars(text),
                _ => chars(&b.to_string()),
            })
            .sum(),
        v => json_chars(v),
    }
}

/// Trace of one Claude Code `--output-format stream-json --verbose` session.
///
/// Main-agent `tool_use` blocks only (`parent_tool_use_id` null), like `claude_usage`. A
/// message spans several events with the same id and usage; each id counts once. The tokens of
/// a call are the cumulative input (fresh, cache writes, cache reads) through the first new
/// message after the call's message.
pub fn claude_trace(events: &str) -> Result<Vec<Call>, String> {
    let mut calls: Vec<Call> = Vec::new();
    let mut by_id: HashMap<String, usize> = HashMap::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut pending: Vec<usize> = Vec::new();
    let mut cumulative: u64 = 0;
    for (index, line) in events.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let event: Value =
            serde_json::from_str(line).map_err(|e| format!("Claude line {}: {e}", index + 1))?;
        if !event["parent_tool_use_id"].is_null() {
            continue;
        }
        let message = &event["message"];
        let blocks = message["content"].as_array().map_or(&[][..], Vec::as_slice);
        match event["type"].as_str() {
            Some("assistant") => {
                // An event without a message id is its own API call.
                let new = message["id"]
                    .as_str()
                    .is_none_or(|id| seen.insert(id.to_owned()));
                if new {
                    let usage = &message["usage"];
                    cumulative += [
                        "input_tokens",
                        "cache_creation_input_tokens",
                        "cache_read_input_tokens",
                    ]
                    .iter()
                    .map(|k| usage[k].as_u64().unwrap_or(0))
                    .sum::<u64>();
                    for i in pending.drain(..) {
                        calls[i].input_tokens = Some(cumulative);
                    }
                }
                for block in blocks.iter().filter(|b| b["type"] == "tool_use") {
                    let name = block["name"].as_str().unwrap_or_default();
                    let input = &block["input"];
                    let (kind, input_chars, programs) = match input["command"].as_str() {
                        Some(command) if name == "Bash" => (
                            command_kind(command),
                            chars(command),
                            Some(command_programs(command)),
                        ),
                        _ => (name.to_owned(), json_chars(input), None),
                    };
                    if let Some(id) = block["id"].as_str() {
                        by_id.insert(id.to_owned(), calls.len());
                    }
                    pending.push(calls.len());
                    calls.push(Call {
                        kind,
                        input_chars,
                        output_chars: 0,
                        input_tokens: None,
                        programs,
                        failed: None,
                        diagnostics: None,
                    });
                }
            }
            Some("user") => {
                for block in blocks.iter().filter(|b| b["type"] == "tool_result") {
                    let call = block["tool_use_id"].as_str().and_then(|id| by_id.get(id));
                    if let Some(&i) = call {
                        let call = &mut calls[i];
                        call.output_chars = result_chars(&block["content"]);
                        call.failed = block["is_error"].as_bool();
                        if let Some(programs) = &call.programs {
                            let output = result_text(&block["content"]);
                            call.diagnostics = diagnose(programs, call.failed, &output);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    Ok(calls)
}

/// Codex exec stream item types that are traced calls.
const CODEX_TRACED: [&str; 5] = [
    "command_execution",
    "file_change",
    "mcp_tool_call",
    "web_search",
    "collab_tool_call",
];

/// Trace of one Codex `exec --json` session.
///
/// Lists the actions (commands, file changes, MCP and collab calls, web searches), not the
/// `tool_call` items that wrap them in code mode. Items count once by id; the completed
/// version wins. The log has no per-call usage, so `input_tokens` is `None`; `join_rollout`
/// fills it from the session rollout.
pub fn codex_trace(events: &str) -> Result<Vec<Call>, String> {
    let mut order: Vec<String> = Vec::new();
    let mut items: HashMap<String, Value> = HashMap::new();
    for (index, line) in events.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let event: Value =
            serde_json::from_str(line).map_err(|e| format!("Codex line {}: {e}", index + 1))?;
        let completed = match event["type"].as_str() {
            Some("item.completed") => true,
            Some("item.started") => false,
            _ => continue,
        };
        let item = &event["item"];
        let (Some(kind), Some(id)) = (item["type"].as_str(), item["id"].as_str()) else {
            continue;
        };
        if !CODEX_TRACED.contains(&kind) {
            continue;
        }
        if !items.contains_key(id) {
            order.push(id.to_owned());
        }
        if completed || !items.contains_key(id) {
            items.insert(id.to_owned(), item.clone());
        }
    }
    Ok(order
        .iter()
        .map(|id| {
            let item = &items[id];
            let text = |key: &str| item[key].as_str().unwrap_or_default();
            let (kind, input_chars, output_chars) = match text("type") {
                "command_execution" => (
                    command_kind(text("command")),
                    chars(&unwrap_shell(text("command"))),
                    chars(text("aggregated_output")),
                ),
                "file_change" => ("file_change".to_owned(), 0, 0),
                "web_search" => ("web_search".to_owned(), chars(text("query")), 0),
                "mcp_tool_call" => (
                    format!("mcp:{}.{}", text("server"), text("tool")),
                    json_chars(&item["arguments"]),
                    json_chars(&item["result"]),
                ),
                _ => (
                    format!("collab:{}", text("tool")),
                    json_chars(&item["prompt"]),
                    0,
                ),
            };
            let command = text("type") == "command_execution";
            let programs = command.then(|| command_programs(text("command")));
            let failed = item["exit_code"]
                .as_i64()
                .filter(|_| command)
                .map(|code| code != 0);
            // An item still in progress has no output yet.
            let diagnostics = programs
                .as_deref()
                .filter(|_| item["status"] != "in_progress")
                .and_then(|p| diagnose(p, failed, text("aggregated_output")));
            Call {
                kind,
                input_chars,
                output_chars,
                input_tokens: None,
                programs,
                failed,
                diagnostics,
            }
        })
        .collect())
}

/// The `thread_id` of the `thread.started` event of a Codex `exec --json` session.
pub fn codex_thread(events: &str) -> Option<String> {
    events
        .lines()
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|event| event["type"] == "thread.started")
        .and_then(|event| event["thread_id"].as_str().map(str::to_owned))
}

/// The rollout file of a Codex thread: `<codex_home>/sessions/YYYY/MM/DD/rollout-*-<thread>.jsonl`.
/// The error names the thread, not the path (traces are published).
pub fn find_rollout(codex_home: &Path, thread: &str) -> Result<PathBuf, String> {
    let suffix = format!("-{thread}.jsonl");
    let children = |dir: &Path| -> Vec<PathBuf> {
        std::fs::read_dir(dir)
            .map(|entries| entries.filter_map(|e| e.ok().map(|e| e.path())).collect())
            .unwrap_or_default()
    };
    let mut dirs = vec![codex_home.join("sessions")];
    for _ in 0..3 {
        dirs = dirs
            .iter()
            .flat_map(|d| children(d))
            .filter(|p| p.is_dir())
            .collect();
    }
    dirs.iter()
        .flat_map(|d| children(d))
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("rollout-") && n.ends_with(&suffix))
        })
        .ok_or_else(|| format!("no rollout-*-{thread}.jsonl under $CODEX_HOME/sessions"))
}

/// Exec stream item type of a rollout `item_completed` item type, for the traced calls.
fn exec_item_type(rollout_type: &str) -> Option<&'static str> {
    Some(match rollout_type {
        "CommandExecution" => "command_execution",
        "FileChange" => "file_change",
        "McpToolCall" => "mcp_tool_call",
        "WebSearch" => "web_search",
        "CollabAgentToolCall" => "collab_tool_call",
        _ => return None,
    })
}

/// Fills `input_tokens` of the calls of `codex_trace(events)` from the session rollout: the
/// cumulative input of the first API call after each call completed. On an error no call
/// changes.
///
/// A `token_count` event closes one API call, after the actions it started and their outputs.
/// So an action completed before the k-th distinct total is first seen by call k+1. A total
/// equal to the previous one repeats a call and is skipped. Calls join in completion order;
/// only completed calls of the exec stream join.
pub fn join_rollout(events: &str, rollout: &str, calls: &mut [Call]) -> Result<(), String> {
    // Rollout: (exec item type, distinct totals before it) per action, and the distinct totals.
    let mut actions: Vec<(&str, usize)> = Vec::new();
    let mut totals: Vec<u64> = Vec::new();
    for (index, line) in rollout.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let entry: Value =
            serde_json::from_str(line).map_err(|e| format!("rollout line {}: {e}", index + 1))?;
        let payload = &entry["payload"];
        match payload["type"].as_str() {
            Some("token_count") => {
                let total = payload["info"]["total_token_usage"]["input_tokens"].as_u64();
                if let Some(total) = total.filter(|t| totals.last() != Some(t)) {
                    totals.push(total);
                }
            }
            Some("item_completed") => {
                if let Some(kind) = payload["item"]["type"].as_str().and_then(exec_item_type) {
                    actions.push((kind, totals.len()));
                }
            }
            _ => {}
        }
    }
    // Exec stream: traced item ids by first appearance (the order of `codex_trace`), and
    // (type, position) of the items in order of their first `item.completed`.
    let mut order: Vec<String> = Vec::new();
    let mut completed: Vec<(String, usize)> = Vec::new();
    for line in events.lines() {
        let Ok(event) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if event["type"] != "item.started" && event["type"] != "item.completed" {
            continue;
        }
        let item = &event["item"];
        let (Some(kind), Some(id)) = (item["type"].as_str(), item["id"].as_str()) else {
            continue;
        };
        if !CODEX_TRACED.contains(&kind) {
            continue;
        }
        let position = order.iter().position(|i| i == id).unwrap_or_else(|| {
            order.push(id.to_owned());
            order.len() - 1
        });
        if event["type"] == "item.completed" && !completed.iter().any(|(_, p)| *p == position) {
            completed.push((kind.to_owned(), position));
        }
    }
    if order.len() != calls.len() {
        return Err(format!(
            "{} traced calls, {} in the exec stream; input_tokens left null",
            calls.len(),
            order.len()
        ));
    }
    if actions.len() != completed.len() {
        return Err(format!(
            "{} calls in the rollout, {} completed calls in the exec stream; input_tokens left null",
            actions.len(),
            completed.len()
        ));
    }
    for (n, ((rollout_kind, _), (exec_kind, _))) in actions.iter().zip(&completed).enumerate() {
        if rollout_kind != exec_kind {
            return Err(format!(
                "call {} is a {exec_kind} in the exec stream but a {rollout_kind} in the rollout; input_tokens left null",
                n + 1
            ));
        }
    }
    for ((_, before), (_, position)) in actions.iter().zip(&completed) {
        calls[*position].input_tokens = totals.get(before + 1).copied();
    }
    Ok(())
}

const SUMS: [&str; 6] = [
    "sessions",
    "calls",
    "evals",
    "doc_chars",
    "output_chars",
    "input_chars",
];

/// Per-backend sums over the sessions of trace files (`{"sessions": [...]}` each):
/// `{backend: {sessions, calls, evals, doc_chars, output_chars, input_chars}}`.
/// `doc_chars` are the outputs of doc kinds (`cad spec`, `cad help`, `cad skills ...`),
/// `output_chars` all other outputs; evals are `cad eval` and `bench-python` calls.
pub fn summary(traces: &[Value]) -> Result<Value, String> {
    let mut totals: BTreeMap<String, [u64; 6]> = BTreeMap::new();
    for (t, trace) in traces.iter().enumerate() {
        let sessions = trace["sessions"]
            .as_array()
            .ok_or_else(|| format!("trace {}: expected a `sessions` array", t + 1))?;
        for (s, session) in sessions.iter().enumerate() {
            let at = |what: &str| format!("trace {} session {}: expected {what}", t + 1, s + 1);
            let backend = session["backend"].as_str().ok_or_else(|| at("`backend`"))?;
            let calls = session["calls"]
                .as_array()
                .ok_or_else(|| at("a `calls` array"))?;
            let sum = totals.entry(backend.to_owned()).or_default();
            sum[0] += 1;
            for (c, call) in calls.iter().enumerate() {
                let at = |what: &str| at(&format!("{what} in call {}", c + 1));
                let kind = call["kind"].as_str().ok_or_else(|| at("`kind`"))?;
                let size = |key: &str| {
                    call[key]
                        .as_u64()
                        .ok_or_else(|| at(&format!("unsigned `{key}`")))
                };
                let (input, output) = (size("input_chars")?, size("output_chars")?);
                sum[1] += 1;
                sum[2] += u64::from(is_eval(kind));
                sum[if is_doc(kind) { 3 } else { 4 }] += output;
                sum[5] += input;
            }
        }
    }
    Ok(Value::Object(
        totals
            .into_iter()
            .map(|(backend, sum)| {
                let fields = SUMS.iter().zip(sum).map(|(k, v)| (k.to_string(), json!(v)));
                (backend, Value::Object(fields.collect()))
            })
            .collect(),
    ))
}

/// The summary as a Markdown table, one row per backend.
pub fn markdown(summary: &Value) -> String {
    let mut out = String::from(
        "| backend | sessions | calls | evals | doc chars | other output chars | input chars |\n\
         |---|---|---|---|---|---|---|\n",
    );
    if let Some(backends) = summary.as_object() {
        for (backend, sums) in backends {
            let cells: Vec<String> = SUMS.iter().map(|k| sums[k].to_string()).collect();
            out.push_str(&format!("| {backend} | {} |\n", cells.join(" | ")));
        }
    }
    out
}

/// A program that runs cad or the build123d backend: `cad ...`, `bench-python`, `mcp:cad.*`.
fn is_run(program: &str) -> bool {
    program == "cad"
        || program.starts_with("cad ")
        || program.starts_with("cad>")
        || program.starts_with("bench-python")
        || program.starts_with("mcp:cad.")
}

/// A program that writes a file: a stdout redirect (`cat>.cad`) or a file tool.
fn is_write(program: &str) -> bool {
    program.contains('>')
        || ["Write", "Edit", "MultiEdit", "NotebookEdit", "file_change"].contains(&program)
}

/// Per-backend program counts over trace files: `{backend: {programs: {program: calls},
/// look_around}}`. A call's programs are its `programs`, or `[kind]` when it has none (non-shell
/// calls, traces older than the field). `look_around` counts the calls with no run (`is_run`)
/// and no write (`is_write`), such as `pwd`, `ls`, `Read`.
pub fn program_summary(traces: &[Value]) -> Result<Value, String> {
    let mut totals: BTreeMap<String, (BTreeMap<String, u64>, u64)> = BTreeMap::new();
    for (t, trace) in traces.iter().enumerate() {
        let sessions = trace["sessions"]
            .as_array()
            .ok_or_else(|| format!("trace {}: expected a `sessions` array", t + 1))?;
        for (s, session) in sessions.iter().enumerate() {
            let at = |what: &str| format!("trace {} session {}: expected {what}", t + 1, s + 1);
            let backend = session["backend"].as_str().ok_or_else(|| at("`backend`"))?;
            let calls = session["calls"]
                .as_array()
                .ok_or_else(|| at("a `calls` array"))?;
            let (counts, look_around) = totals.entry(backend.to_owned()).or_default();
            for (c, call) in calls.iter().enumerate() {
                let at = |what: &str| at(&format!("{what} in call {}", c + 1));
                let kind = call["kind"].as_str().ok_or_else(|| at("`kind`"))?;
                let programs: Vec<&str> = match &call["programs"] {
                    Value::Null => vec![kind],
                    Value::Array(items) => items
                        .iter()
                        .map(|p| p.as_str().ok_or_else(|| at("a `programs` string array")))
                        .collect::<Result<_, _>>()?,
                    _ => return Err(at("a `programs` string array")),
                };
                for program in &programs {
                    *counts.entry((*program).to_owned()).or_default() += 1;
                }
                if !programs.iter().any(|p| is_run(p) || is_write(p)) {
                    *look_around += 1;
                }
            }
        }
    }
    Ok(Value::Object(
        totals
            .into_iter()
            .map(|(backend, (counts, look_around))| {
                (
                    backend,
                    json!({"programs": counts, "look_around": look_around}),
                )
            })
            .collect(),
    ))
}

/// The program summary as a Markdown table, one row per backend; programs with the most calls
/// first, ties by name.
pub fn program_markdown(summary: &Value) -> String {
    let mut out = String::from("| backend | look-around calls | programs |\n|---|---|---|\n");
    if let Some(backends) = summary.as_object() {
        for (backend, sums) in backends {
            let mut counts: Vec<(&String, u64)> = sums["programs"]
                .as_object()
                .map(|p| {
                    p.iter()
                        .map(|(k, v)| (k, v.as_u64().unwrap_or(0)))
                        .collect()
                })
                .unwrap_or_default();
            counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            let cells: Vec<String> = counts.iter().map(|(p, n)| format!("{p} {n}")).collect();
            out.push_str(&format!(
                "| {backend} | {} | {} |\n",
                sums["look_around"],
                cells.join(", ")
            ));
        }
    }
    out
}
