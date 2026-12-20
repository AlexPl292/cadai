//! Thin surfaces over a cadai session: the `cad` command line and the stdio MCP server.

pub mod mcp;
pub mod skills;
pub mod slice;

use std::path::Path;
use std::time::Duration;

use cad_core::observe::{fixed, num};
use cad_core::select::Entity;
use cad_kernel::deadline;
use cad_kernel::preview::{encode_png, render, Layout, View};
use cad_kernel::step_check::step_roundtrip;
use cad_kernel::{export, Kernel, KernelError, Mesh, OcctKernel, SubShape};
use cad_lang::Session;

/// The language reference.
pub const SPEC: &str = include_str!("../../../grammar/cad.ebnf");

/// Sections of the built-ins part of [`SPEC`]: (topic, text). A section starts at a line
/// indented by 3 spaces with a capital letter (`   Shapes:`); its topic is the header up to ` (` or `:`, in lower
/// case with `-` for spaces (`edge-features`). The grammar before the built-ins is `grammar`.
pub fn spec_sections() -> Vec<(String, &'static str)> {
    let start = SPEC.find("(* Built-ins").unwrap_or(SPEC.len());
    let mut sections = Vec::new();
    let mut begin: Option<(String, usize)> = None;
    let mut pos = start;
    for line in SPEC[start..].split_inclusive('\n') {
        let header = line
            .strip_prefix("   ")
            .filter(|l| l.starts_with(|c: char| c.is_ascii_uppercase()));
        if let Some(h) = header {
            match begin.take() {
                Some((topic, b)) => sections.push((topic, &SPEC[b..pos])),
                None => sections.push(("grammar".to_string(), &SPEC[..pos])),
            }
            let name = h.split([':', '(']).next().unwrap_or(h).trim();
            begin = Some((name.to_lowercase().replace(' ', "-"), pos));
        }
        pos += line.len();
    }
    if let Some((topic, b)) = begin {
        sections.push((topic, SPEC[b..].trim_end_matches([' ', '*', ')', '\n'])));
    }
    sections
}

/// The section of [`SPEC`] for `topic`, in this order: a section name; the section that
/// defines the function `topic(` (first a line that starts with it, then an item of a comma
/// list like `Numbers: sqrt(x), abs(x)`); the section that lists `topic` as an alias
/// (`box(...)   [cube, cuboid]`); the first section that mentions `topic(`.
pub fn spec_topic(topic: &str) -> Result<String, String> {
    let sections = spec_sections();
    let key = topic.trim().to_lowercase();
    let line_end = |text: &str| format!("{}\n", text.trim_end_matches('\n'));
    if let Some((_, text)) = sections.iter().find(|(t, _)| *t == key) {
        return Ok(line_end(text));
    }
    let call = format!("{key}(");
    let word_at = |text: &str, i: usize| {
        text[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'))
    };
    let starts = |text: &str| text.lines().any(|l| l.trim_start().starts_with(&call));
    let lists = |text: &str| {
        text.lines().any(|l| {
            let l = l.trim_start();
            let list = l.split_once(": ").map_or(l, |(_, r)| r);
            list.split(", ")
                .any(|item| item.trim_start().starts_with(&call))
        })
    };
    let aliases = |text: &str| {
        text.split("  [").skip(1).any(|rest| {
            rest.split_once(']').is_some_and(|(list, _)| {
                list.split(", ")
                    .any(|a| a.trim().eq_ignore_ascii_case(&key))
            })
        })
    };
    let mentions = |text: &str| text.match_indices(&call).any(|(i, _)| word_at(text, i));
    let built_ins = || sections.iter().skip(1);
    let found = if key.is_empty() {
        None
    } else {
        built_ins()
            .find(|(_, t)| starts(t))
            .or_else(|| built_ins().find(|(_, t)| lists(t)))
            .or_else(|| built_ins().find(|(_, t)| aliases(t)))
            .or_else(|| built_ins().find(|(_, t)| mentions(t)))
    };
    match found {
        Some((_, text)) => Ok(line_end(text)),
        None => Err(format!(
            "no reference topic `{topic}`. Hint: run `cad spec <topic>` with a built-in \
             function name (`fillet`, `extrude`) or one of: {}.",
            sections
                .iter()
                .map(|(t, _)| format!("`{t}`"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Command-line help.
pub const USAGE: &str = "\
usage: cad <command> [args] [--timeout <seconds>]
--timeout: time limit of the kernel work of one command (default 60); for mcp, of one tool call
commands:
  eval <file.cad>                     evaluate a model, print its observation
  inspect <file.cad> [--part NAME] [--select SEL]
                                      list the faces and edges of a part (default: result)
                                      with tags; SEL, a selector as written after a part
                                      (faces(\">Z\"), edges(\"|Z\", min_x=10)), lists only those
  export <file.cad> <out> [--view V] [--no-step-check]
                                      write the result part; format from the extension:
                                      .step/.stp, .stl, .3mf, .glb, .png (V: front, top,
                                      right, iso, sheet; default iso). 3MF: mm, one object
                                      per solid (slicer input). A STEP file is re-read and
                                      compared with the part (validity, solids, volume,
                                      bbox); --no-step-check skips that for very large parts
  slice <file.cad> --printer P [--process Q] [--filament F]... -o <out>
                                      slice the result part into G-code with OrcaSlicer,
                                      Bambu Studio or PrusaSlicer; P, Q, F: exact system
                                      preset names of the slicer or profile files (JSON,
                                      full, no `inherits`; PrusaSlicer: .ini, and names
                                      only as a full set P, Q, F); out: .gcode.3mf (print
                                      job; not PrusaSlicer), .gcode, or .bgcode (binary;
                                      PrusaSlicer). Prints time, filament, layers,
                                      warnings. The slicer: CADAI_SLICER, else the first
                                      of OrcaSlicer, Bambu Studio, PrusaSlicer on PATH or
                                      as a macOS app. The slicer run gets its own
                                      --timeout window
  spec [topic]                        print the language reference, or one section of it
                                      (a function name like fillet, or a section like selectors)
  skills list                         list the skills: how to model with cadai, step by step
  skills show <name> [file]           print a skill (SKILL.md, or one of its files)
  mcp                                 run the MCP server on stdin/stdout";

/// Side of one PNG preview cell in pixels.
pub const PREVIEW_PX: u32 = 512;

/// Output format of an export, from the file extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Step,
    Stl,
    ThreeMf,
    Glb,
    Png,
}

impl Format {
    /// Format of `path` by its extension (case-insensitive).
    pub fn of(path: &Path) -> Result<Format, String> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase);
        match ext.as_deref() {
            Some("step" | "stp") => Ok(Format::Step),
            Some("stl") => Ok(Format::Stl),
            Some("3mf") => Ok(Format::ThreeMf),
            Some("glb") => Ok(Format::Glb),
            Some("png") => Ok(Format::Png),
            other => Err(format!(
                "cannot export to `{}`: unknown file extension {}. Hint: use one of .step \
                 (or .stp), .stl, .3mf, .glb, .png.",
                path.display(),
                other.map_or("(none)".to_string(), |e| format!("`.{e}`"))
            )),
        }
    }
}

/// Preview layout named `view`: `front`, `top`, `right`, `iso` or `sheet` (four views).
pub fn layout(view: &str) -> Result<Layout, String> {
    match view.to_ascii_lowercase().as_str() {
        "front" => Ok(Layout::Single(View::Front)),
        "top" => Ok(Layout::Single(View::Top)),
        "right" => Ok(Layout::Single(View::Right)),
        "iso" => Ok(Layout::Single(View::Iso)),
        "sheet" => Ok(Layout::FourView),
        _ => Err(format!(
            "unknown view `{view}`. Hint: use one of front, top, right, iso, sheet \
             (sheet = all four views)."
        )),
    }
}

/// Mesh tolerance for `shape`: 1e-3 of its bounding-box diagonal.
fn mesh_tolerance<K: Kernel>(kernel: &K, shape: &K::Shape) -> Result<f64, KernelError> {
    let b = kernel.metrics(shape)?.bbox;
    let diag = (0..3)
        .map(|i| (b.max[i] - b.min[i]).powi(2))
        .sum::<f64>()
        .sqrt();
    Ok((diag * 1e-3).max(1e-6))
}

/// Triangle mesh of `shape` with the tolerance of `mesh_tolerance`.
fn mesh<K: Kernel>(kernel: &K, shape: &K::Shape) -> Result<Mesh, KernelError> {
    kernel.mesh(shape, mesh_tolerance(kernel, shape)?)
}

/// PNG preview of `shape`.
pub fn preview<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    layout: Layout,
) -> Result<Vec<u8>, KernelError> {
    encode_png(&render(&mesh(kernel, shape)?, layout, PREVIEW_PX)?)
}

/// Writes `shape` to `path` in the format of its extension; `layout` applies to PNG. A STEP
/// file is re-read and compared with `shape` unless `step_check` is false. Returns the
/// report line (`wrote <path>`, plus the STEP check result).
pub fn export_to<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    path: &Path,
    layout: Layout,
    step_check: bool,
) -> Result<String, String> {
    let format = Format::of(path)?;
    let r = match format {
        Format::Step => kernel.export_step(shape, path).and_then(|()| {
            if step_check {
                step_roundtrip(kernel, shape, path)
                    .map(|()| "; STEP re-read: valid, same solids, volume and bbox".to_string())
            } else {
                Ok("; STEP round-trip check skipped".to_string())
            }
        }),
        Format::Stl => mesh(kernel, shape)
            .and_then(|m| export::write_stl(&m, path))
            .map(|()| String::new()),
        Format::ThreeMf => mesh_tolerance(kernel, shape)
            .and_then(|tol| kernel.mesh_solids(shape, tol))
            .and_then(|m| export::write_3mf(&m, path))
            .map(|()| String::new()),
        Format::Glb => mesh(kernel, shape)
            .and_then(|m| export::write_glb(&m, path))
            .map(|()| String::new()),
        Format::Png => mesh(kernel, shape)
            .and_then(|m| cad_kernel::preview::write_png(&m, layout, PREVIEW_PX, path))
            .map(|()| String::new()),
    };
    r.map(|note| format!("wrote {}{note}", path.display()))
        .map_err(|e| e.to_string())
}

/// Faces and edges of `shape`, one line each: kind, tags, size, center, and the axis data
/// of the kind (normal, direction, radius, axis).
pub fn inspect<K: Kernel>(kernel: &K, shape: &K::Shape) -> Result<String, KernelError> {
    let faces = item_lines(kernel, shape, Entity::Face)?;
    let edges = item_lines(kernel, shape, Entity::Edge)?;
    Ok(format!(
        "faces {}\n{}edges {}\n{}",
        faces.len(),
        faces.concat(),
        edges.len(),
        edges.concat()
    ))
}

/// [`inspect`] of the part `part` of `model` (default: the result part). With `select` (a
/// selector call as written after a part, e.g. `faces(">Z")`), only the picked faces or
/// edges: a count line `faces 3 of 35`, then their lines as in the full output (same ids).
pub fn inspect_part<K: Kernel>(
    kernel: &K,
    model: &cad_lang::Model<K::Shape>,
    part: Option<&str>,
    select: Option<&str>,
) -> Result<String, String> {
    let name = part.unwrap_or(&model.result_name);
    let Some((_, shape)) = model.parts.iter().find(|(n, _)| n == name) else {
        let known: Vec<String> = model.parts.iter().map(|(n, _)| format!("`{n}`")).collect();
        return Err(format!(
            "no part named `{name}`. Hint: parts of the model: {}.",
            known.join(", ")
        ));
    };
    let Some(selector) = select else {
        return inspect(kernel, shape).map_err(|e| e.to_string());
    };
    let pick = cad_lang::select_part(kernel, shape, selector).map_err(|e| {
        format!(
            "selector `{selector}`, col {}: {} Hint: {}",
            e.col, e.message, e.hint
        )
    })?;
    let entity = pick.selection.entity;
    let lines = item_lines(kernel, shape, entity).map_err(|e| e.to_string())?;
    let mut out = format!(
        "{} {} of {}\n",
        entity.plural(),
        pick.selection.indices.len(),
        lines.len()
    );
    for &i in &pick.selection.indices {
        out.push_str(&lines[i]);
    }
    if let Some(why) = pick.no_match {
        out.push_str(&why);
        out.push('\n');
    }
    Ok(out)
}

/// One [`inspect`] line per face or edge of `shape`, in kernel order.
fn item_lines<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    entity: Entity,
) -> Result<Vec<String>, KernelError> {
    let b = kernel.metrics(shape)?.bbox;
    let scale = (0..3).fold(0.0_f64, |a, i| a.max(b.max[i] - b.min[i]));
    let (prefix, size, items) = match entity {
        Entity::Face => ('f', "area", kernel.faces(shape)?),
        Entity::Edge => ('e', "length", kernel.edges(shape)?),
    };
    Ok(items
        .iter()
        .enumerate()
        .map(|(i, s)| item(prefix, i, s, size, scale))
        .collect())
}

fn item(prefix: char, i: usize, s: &SubShape, size: &str, scale: f64) -> String {
    let point = |p: [f64; 3]| {
        format!(
            "({}, {}, {})",
            fixed(p[0], scale),
            fixed(p[1], scale),
            fixed(p[2], scale)
        )
    };
    let unit = |v: [f64; 3]| {
        format!(
            "({}, {}, {})",
            fixed(v[0], 1.0),
            fixed(v[1], 1.0),
            fixed(v[2], 1.0)
        )
    };
    let tags = if s.tags.is_empty() {
        "-".to_string()
    } else {
        s.tags.join(",")
    };
    let mut line = format!(
        "{prefix}{} {} tags={tags} {size}={} center={}",
        i + 1,
        s.kind.name(),
        num(s.size),
        point(s.center)
    );
    if let Some(r) = s.radius {
        line.push_str(&format!(" r={}", num(r)));
    }
    if let Some(n) = s.normal {
        line.push_str(&format!(" normal={}", unit(n)));
    }
    if let Some(d) = s.direction {
        line.push_str(&format!(" dir={}", unit(d)));
    }
    if let Some(a) = s.axis {
        line.push_str(&format!(" axis={}", unit(a)));
    }
    line.push('\n');
    line
}

/// Runs the `cad` command line with `args` (without the program name). Returns the exit code:
/// 0 success, 1 the model or the output failed, 2 a usage error.
pub fn run(args: &[String]) -> i32 {
    let mut a: Vec<&str> = args.iter().map(String::as_str).collect();
    let limit = match a.iter().position(|&x| x == "--timeout") {
        None => deadline::DEFAULT_LIMIT,
        Some(i) => {
            let Some(value) = a.get(i + 1) else {
                return usage("`--timeout` needs a number of seconds");
            };
            match parse_timeout(value) {
                Ok(d) => {
                    a.drain(i..i + 2);
                    d
                }
                Err(e) => return usage(&e),
            }
        }
    };
    let kernel = OcctKernel;
    // `mcp` gives each tool call its own window.
    let _window = (a.first() != Some(&"mcp")).then(|| deadline::Scope::start(limit));
    let result = match a.as_slice() {
        ["eval", file] => load(&kernel, file).map(|(_, obs)| println!("{obs}")),
        ["inspect", file, rest @ ..] => {
            let mut part = None;
            let mut select = None;
            let mut opts = rest;
            loop {
                match opts {
                    [] => break,
                    ["--part", v, more @ ..] => {
                        part = Some(*v);
                        opts = more;
                    }
                    ["--select", v, more @ ..] => {
                        select = Some(*v);
                        opts = more;
                    }
                    _ => return usage(&format!("unexpected arguments {rest:?}")),
                }
            }
            load(&kernel, file).and_then(|(s, _)| {
                let model = s.model().expect("a model is committed");
                inspect_part(&kernel, model, part, select)
                    .map(|t| print!("{t}"))
                    .map_err(|e| format!("{file}: {e}"))
            })
        }
        ["export", file, out, rest @ ..] => {
            let mut view = "iso";
            let mut step_check = true;
            let mut opts = rest;
            loop {
                match opts {
                    [] => break,
                    ["--view", v, more @ ..] => {
                        view = v;
                        opts = more;
                    }
                    ["--no-step-check", more @ ..] => {
                        step_check = false;
                        opts = more;
                    }
                    _ => return usage(&format!("unexpected arguments {rest:?}")),
                }
            }
            layout(view).and_then(|lay| {
                Format::of(Path::new(out))?;
                let (s, _) = load(&kernel, file)?;
                let shape = s.model().expect("a model is committed").result();
                let report = export_to(&kernel, shape, Path::new(out), lay, step_check)?;
                println!("{report}");
                Ok(())
            })
        }
        ["slice", file, rest @ ..] => {
            let mut presets = slice::Presets::default();
            let mut printer = None;
            let mut out = None;
            let mut opts = rest;
            loop {
                match opts {
                    [] => break,
                    ["--printer", v, more @ ..] => {
                        printer = Some(*v);
                        opts = more;
                    }
                    ["--process", v, more @ ..] => {
                        presets.process = Some(v.to_string());
                        opts = more;
                    }
                    ["--filament", v, more @ ..] => {
                        presets.filaments.push(v.to_string());
                        opts = more;
                    }
                    ["-o" | "--output", v, more @ ..] => {
                        out = Some(*v);
                        opts = more;
                    }
                    _ => return usage(&format!("unexpected arguments {rest:?}")),
                }
            }
            let Some(printer) = printer else {
                return usage("`slice` needs --printer <system preset name or profile file>");
            };
            let Some(out) = out else {
                return usage("`slice` needs -o <out.gcode.3mf, out.gcode or out.bgcode>");
            };
            if let Err(e) = slice::Output::of(Path::new(out)) {
                return usage(&e);
            }
            presets.printer = printer.to_string();
            slice::find_installed().and_then(|slicer| {
                let (s, _) = load(&kernel, file)?;
                let shape = s.model().expect("a model is committed").result();
                let r = slice::slice(&kernel, shape, &slicer, &presets, Path::new(out), limit)?;
                print!("{r}");
                Ok(())
            })
        }
        ["spec"] => {
            print!("{SPEC}");
            Ok(())
        }
        ["spec", topic] => spec_topic(topic).map(|t| print!("{t}")),
        ["skills", "list"] => {
            print!("{}", skills::listing());
            Ok(())
        }
        ["skills", "show", name, rest @ ..] => {
            let file = match rest {
                [] => "SKILL.md",
                [f] => f,
                _ => return usage(&format!("unexpected arguments {rest:?}")),
            };
            skills::file(name, file).map(|t| print!("{t}"))
        }
        ["mcp"] => {
            let stdin = std::io::stdin().lock();
            let stdout = std::io::stdout().lock();
            mcp::serve(stdin, stdout, limit).map_err(|e| format!("MCP server I/O error: {e}"))
        }
        ["help" | "--help" | "-h"] => {
            println!("{USAGE}");
            Ok(())
        }
        [] => return usage("no command given"),
        [cmd, ..] => return usage(&format!("wrong arguments for `{cmd}`")),
    };
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("cad: {e}");
            1
        }
    }
}

/// A time limit in seconds: a finite number above 0.
pub(crate) fn parse_timeout(text: &str) -> Result<Duration, String> {
    match text.parse::<f64>() {
        Ok(s) if s.is_finite() && s > 0.0 && s < 1e9 => Ok(Duration::from_secs_f64(s)),
        _ => Err(format!(
            "`--timeout` (`timeout`) must be a number of seconds above 0, got `{text}`"
        )),
    }
}

fn usage(problem: &str) -> i32 {
    eprintln!("cad: {problem}.\n{USAGE}");
    2
}

/// Reads and evaluates `file` in a new session; returns the session and the observation.
fn load<'k>(
    kernel: &'k OcctKernel,
    file: &str,
) -> Result<(Session<'k, OcctKernel>, String), String> {
    let src = std::fs::read_to_string(file)
        .map_err(|e| format!("{file}: cannot read the model file: {e}."))?;
    let mut session = Session::new(kernel);
    let obs = session.eval(&src).map_err(|e| format!("{file}: {e}"))?;
    Ok((session, obs))
}
