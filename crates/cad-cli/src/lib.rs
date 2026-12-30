//! Thin surfaces over a cadai session: the `cad` command line and the stdio MCP server.

pub mod mcp;
pub mod skills;
pub mod slice;
pub mod view;

use std::path::Path;
use std::time::Duration;

use cad_core::observe::{fixed, num};
use cad_core::select::Entity;
use cad_kernel::deadline;
use cad_kernel::preview::{encode_png, render_part, Layout, View};
use cad_kernel::step_check::step_roundtrip;
use cad_kernel::{export, Deflection, Kernel, KernelError, OcctKernel, SubShape};
use cad_lang::{PartEvalError, Session};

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

/// The text of [`SPEC`] for `topic`: a section name gives the whole section; a function
/// name or alias gives the section header, the function's entry and a line
/// `more: cad spec <section>` (lookup order in [`find_topic`]).
pub fn spec_topic(topic: &str) -> Result<String, String> {
    spec_topics(&[topic])
}

/// The reference text for several topics (see [`spec_topic`]), each once, in the given order,
/// a blank line between. A function entry is left out when its section is requested too.
/// No topics: the whole reference. An unknown topic is an error and gives no text.
pub fn spec_topics<S: AsRef<str>>(topics: &[S]) -> Result<String, String> {
    if topics.is_empty() {
        return Ok(SPEC.to_string());
    }
    let sections = spec_sections();
    let found = topics
        .iter()
        .map(|t| find_topic(&sections, t.as_ref()))
        .collect::<Result<Vec<_>, _>>()?;
    let mut parts: Vec<&Found> = Vec::new();
    for f in &found {
        let covered = matches!(f, Found::Entry(i, ..) if found.contains(&Found::Section(*i)));
        if !covered && !parts.contains(&f) {
            parts.push(f);
        }
    }
    let line_end = |text: &str| format!("{}\n", text.trim_end_matches('\n'));
    Ok(parts
        .iter()
        .map(|f| match **f {
            Found::Section(i) => line_end(sections[i].1),
            Found::Entry(i, start, end) => {
                let (topic, text) = &sections[i];
                let header = section_entries(text).0.min(start);
                format!(
                    "{}{}more: cad spec {topic}\n",
                    &text[..header],
                    line_end(&text[start..end])
                )
            }
        })
        .collect::<Vec<_>>()
        .join("\n"))
}

/// A byte range of a section text.
type Span = (usize, usize);

/// What a reference topic names, by index into [`spec_sections`].
#[derive(PartialEq)]
enum Found {
    /// The whole section.
    Section(usize),
    /// Entries of the section: a byte range of its text.
    Entry(usize, usize, usize),
}

/// The header length and the entries (byte ranges) of a section text. An entry starts at a
/// line indented by exactly 5 spaces and runs up to the next line indented by 5 or less; the
/// header is the text before the first entry. A section whose header lists calls after its
/// name (`Numbers: sqrt(x), abs(x)`) is one entry from its first byte, with no header.
fn section_entries(text: &str) -> (usize, Vec<(usize, usize)>) {
    let first = text.lines().next().unwrap_or("").trim_start();
    let header_calls = first
        .find([':', '('])
        .is_some_and(|i| first[i..].starts_with(':') && first[i..].contains('('));
    if header_calls {
        return (0, vec![(0, text.len())]);
    }
    let mut header = text.len();
    let mut entries: Vec<(usize, usize)> = Vec::new();
    let mut open = false;
    let mut pos = 0;
    for line in text.split_inclusive('\n') {
        let indent = line.len() - line.trim_start_matches(' ').len();
        if !line.trim().is_empty() && indent <= 5 {
            if open {
                if let Some(last) = entries.last_mut() {
                    last.1 = pos;
                }
            }
            open = indent == 5;
            if open {
                header = header.min(pos);
                entries.push((pos, text.len()));
            }
        }
        pos += line.len();
    }
    (header, entries)
}

/// Other names of sections: (alias, section topic).
const SECTION_ALIASES: &[(&str, &str)] = &[("math", "numbers")];

/// The names in the alias lists of `text`: a `[a, b]` list of identifiers that follows a
/// function signature (`)` and spaces before it: `union(a, b) [fuse, add]`) or starts a
/// continuation line, and ends at a space or the line end. Optional arguments
/// (`, [depth]`, `[csk_angle])`) and points (`[radius, 0, 0]`) are not alias lists.
fn alias_lists(text: &str) -> impl Iterator<Item = &str> {
    let ident = |s: &str| {
        s.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
            && s.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    text.lines().flat_map(move |line| {
        line.match_indices('[')
            .filter_map(move |(i, _)| {
                let before = &line[..i];
                let lead = before.trim_end();
                let opens = (before.is_empty() || before.ends_with(' '))
                    && (lead.is_empty() || lead.ends_with(')'));
                let (list, after) = line[i + 1..].split_once(']').filter(|_| opens)?;
                let items: Vec<&str> = list.split(", ").collect();
                let closes = after.is_empty() || after.starts_with(' ');
                (closes && items.iter().all(|a| ident(a))).then_some(items)
            })
            .flatten()
    })
}

/// Finds `topic`, in this order: a section name (or a name in [`SECTION_ALIASES`]); the
/// entry that defines the function `topic(` (entries whose first line starts with it, then
/// an entry whose first line lists it, like `union(a, b) ... difference(a, b)`); the entry
/// that lists `topic` as an alias (`box(...)   [cube, cuboid]`, read by [`alias_lists`]);
/// the first entry that mentions `topic(`; the first section that mentions it.
fn find_topic(sections: &[(String, &str)], topic: &str) -> Result<Found, String> {
    let key = topic.trim().to_lowercase();
    let section = SECTION_ALIASES
        .iter()
        .find(|(alias, _)| *alias == key)
        .map_or(key.as_str(), |(_, name)| name);
    if let Some(i) = sections.iter().position(|(t, _)| t == section) {
        return Ok(Found::Section(i));
    }
    let call = format!("{key}(");
    let word_at = |text: &str, i: usize| {
        text[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_' || c == '.'))
    };
    let mentions = |text: &str| text.match_indices(&call).any(|(i, _)| word_at(text, i));
    let aliases = |text: &str| alias_lists(text).any(|a| a.eq_ignore_ascii_case(&key));
    let parsed: Vec<(usize, &str, Vec<Span>)> = sections
        .iter()
        .enumerate()
        .skip(1)
        .map(|(i, (_, text))| (i, *text, section_entries(text).1))
        .collect();
    // The signature of an entry: its first line; all of a one-entry section (`Numbers:`).
    let signature = |text: &'_ str, (start, end): (usize, usize)| -> String {
        let entry = &text[start..end];
        if start == 0 {
            entry.to_string()
        } else {
            entry.lines().next().unwrap_or("").to_string()
        }
    };
    let find = |all: bool, hit: &dyn Fn(&str, (usize, usize)) -> bool| {
        parsed.iter().find_map(|(i, text, entries)| {
            let hits: Vec<_> = entries.iter().filter(|e| hit(text, **e)).collect();
            let (first, last) = (hits.first()?, hits.last()?);
            let end = if all { last.1 } else { first.1 };
            Some(Found::Entry(*i, first.0, end))
        })
    };
    let found = if key.is_empty() {
        None
    } else {
        find(true, &|t, e| {
            signature(t, e).trim_start().starts_with(&call)
        })
        .or_else(|| find(false, &|t, e| mentions(&signature(t, e))))
        .or_else(|| find(false, &|t, (s, e)| aliases(&t[s..e])))
        .or_else(|| find(false, &|t, (s, e)| mentions(&t[s..e])))
        .or_else(|| {
            parsed
                .iter()
                .find(|(_, text, _)| mentions(text))
                .map(|(i, text, _)| Found::Entry(*i, 0, text.len()))
        })
    };
    found.ok_or_else(|| {
        format!(
            "no reference topic `{topic}`. Hint: run `cad spec <topic>...` with built-in \
             function names (`fillet`, `extrude`) or one of: {}.",
            sections
                .iter()
                .map(|(t, _)| format!("`{t}`"))
                .collect::<Vec<_>>()
                .join(", ")
        )
    })
}

/// Command-line help.
pub const USAGE: &str = "\
usage: cad <command> [args] [--timeout <seconds>]
--timeout: time limit of the kernel work of one command (default 60); for mcp, of one tool call
commands:
  eval <file.cad> [--part NAME]       evaluate a model, print its observation; --part: of
                                      NAME, evaluated only up to its last assignment (a
                                      later statement that fails does not matter)
  inspect <file.cad> [--part NAME] [--select SEL]
                                      list the faces and edges of the result part, or of
                                      NAME (evaluated only up to it), with tags; SEL, a
                                      selector as written after a part (faces(\">Z\"),
                                      edges(\"|Z\", min_x=10)), lists only those
  export <file.cad> <out> [--part NAME] [--view V] [--no-step-check]
         [--tolerance T] [--angle A]
                                      write the result part, or NAME (evaluated only up to
                                      it); format from the extension:
                                      .step/.stp, .stl, .3mf, .glb, .png (V: front, top,
                                      right, iso, sheet; default iso). 3MF: mm, one object
                                      per solid (slicer input). A STEP file is re-read and
                                      compared with the part (validity, solids, volume,
                                      bbox); --no-step-check skips that for very large parts.
                                      Mesh fineness (.stl, .3mf, .glb, .png): --tolerance T,
                                      largest distance mesh to surface in mm (default 1e-3
                                      of the bbox diagonal; e.g. 0.01 for a fine print);
                                      --angle A, largest angle between neighbouring
                                      triangles in degrees, 0 < A <= 90 (default 17.19)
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
  spec [topic]...                     print the language reference, or parts of it: a
                                      function's entry (fillet) or a section (selectors);
                                      several topics in one call: cad spec polyline sweep
  view <file.cad> [--port N] [--no-open]
                                      serve a 3D viewer of the result part on
                                      http://127.0.0.1:N/ (default 8317, 0: any free port)
                                      and open it in the browser: drag to rotate, right
                                      drag to pan, wheel to zoom. Reloads when the file
                                      changes. GET /model: JSON mesh and edges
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

/// PNG preview of `shape`.
pub fn preview<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    layout: Layout,
) -> Result<Vec<u8>, KernelError> {
    let (m, edges) = kernel.mesh_with_edges(shape, mesh_tolerance(kernel, shape)?)?;
    encode_png(&render_part(&m, &edges, layout, PREVIEW_PX)?)
}

/// Deflection of a mesh export (STL, 3MF, GLB, PNG): linear in mm, angular in degrees;
/// `None` takes the default (1e-3 of the bbox diagonal; 0.3 rad).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MeshOptions {
    /// Linear deflection, mm.
    pub tolerance: Option<f64>,
    /// Angular deflection, degrees.
    pub angle: Option<f64>,
    /// Prefix of the option names in error messages: `--` for the CLI flags, empty for
    /// the MCP arguments.
    pub prefix: &'static str,
}

/// [`MeshOptions`] from the raw option values; a value that is not a number, a tolerance
/// that is not above 0 or an angle outside (0, 90] is an error that names the option
/// (`prefix` + `tolerance` or `angle`) and the valid range.
pub fn mesh_options(
    tolerance: Option<&str>,
    angle: Option<&str>,
    prefix: &'static str,
) -> Result<MeshOptions, String> {
    let tolerance = tolerance
        .map(|v| match v.trim().parse::<f64>() {
            Ok(t) if t.is_finite() && t > 0.0 => Ok(t),
            _ => Err(format!(
                "`{prefix}tolerance {v}` is not valid: the linear deflection (largest distance \
                 between mesh and surface, mm) must be a number greater than 0, e.g. 0.01 for a \
                 fine mesh. The default is 1e-3 of the bounding-box diagonal."
            )),
        })
        .transpose()?;
    let angle = angle
        .map(|v| match v.trim().parse::<f64>() {
            Ok(a) if a > 0.0 && a <= 90.0 => Ok(a),
            _ => Err(format!(
                "`{prefix}angle {v}` is not valid: the angular deflection (largest angle \
                 between neighbouring triangles, degrees) must lie in (0, 90], e.g. 5 for a \
                 fine mesh. The default is {}°.",
                num(Deflection::DEFAULT_ANGULAR.to_degrees())
            )),
        })
        .transpose()?;
    Ok(MeshOptions {
        tolerance,
        angle,
        prefix,
    })
}

/// [`export_to`] with the mesh deflection `mesh`. The report line of a mesh format names
/// the linear and angular deflection used. A deflection with a STEP path is an error.
pub fn export_with<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    path: &Path,
    layout: Layout,
    step_check: bool,
    mesh: MeshOptions,
) -> Result<String, String> {
    let format = check_mesh_format(path, mesh)?;
    if format == Format::Step {
        return export_to(kernel, shape, path, layout, step_check);
    }
    let deflection = Deflection {
        linear: match mesh.tolerance {
            Some(t) => t,
            None => mesh_tolerance(kernel, shape).map_err(|e| e.to_string())?,
        },
        angular: mesh
            .angle
            .map_or(Deflection::DEFAULT_ANGULAR, f64::to_radians),
    };
    let r = match format {
        Format::Step => unreachable!("STEP is written above"),
        Format::Stl => kernel
            .mesh_deflected(shape, deflection)
            .and_then(|m| export::write_stl(&m, path)),
        Format::ThreeMf => kernel
            .mesh_solids_deflected(shape, deflection)
            .and_then(|m| export::write_3mf(&m, path)),
        Format::Glb => kernel
            .mesh_deflected(shape, deflection)
            .and_then(|m| export::write_glb(&m, path)),
        Format::Png => kernel
            .mesh_with_edges_deflected(shape, deflection)
            .and_then(|(m, edges)| {
                cad_kernel::preview::write_part_png(&m, &edges, layout, PREVIEW_PX, path)
            }),
    };
    r.map_err(|e| e.to_string())?;
    Ok(format!(
        "wrote {}; mesh: linear deflection {} mm, angular deflection {}°",
        path.display(),
        num(deflection.linear),
        num(deflection.angular.to_degrees())
    ))
}

/// The format of `path`; a deflection in `mesh` with a STEP path is an error.
pub fn check_mesh_format(path: &Path, mesh: MeshOptions) -> Result<Format, String> {
    let format = Format::of(path)?;
    let name = if mesh.tolerance.is_some() {
        "tolerance"
    } else if mesh.angle.is_some() {
        "angle"
    } else {
        return Ok(format);
    };
    if format != Format::Step {
        return Ok(format);
    }
    Err(format!(
        "`{p}{name}` does not apply to `{}`: STEP is exact (it stores the B-rep, not a \
         mesh). The flag applies to the mesh formats .stl, .3mf, .glb and .png. Hint: drop \
         `{p}{name}`, or export to .stl.",
        path.display(),
        p = mesh.prefix
    ))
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
    if Format::of(path)? != Format::Step {
        return export_with(
            kernel,
            shape,
            path,
            layout,
            step_check,
            MeshOptions::default(),
        );
    }
    kernel
        .export_step(shape, path)
        .and_then(|()| {
            if step_check {
                step_roundtrip(kernel, shape, path)
                    .map(|()| "; STEP re-read: valid, same solids, volume and bbox")
            } else {
                Ok("; STEP round-trip check skipped")
            }
        })
        .map(|note| format!("wrote {}{note}", path.display()))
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
        None => deadline::default_limit(),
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
    if let [cmd, rest @ ..] = a.as_slice() {
        if rest.iter().any(|x| matches!(*x, "--help" | "-h")) {
            if let Some(text) = command_usage(cmd) {
                println!("{text}");
                return 0;
            }
        }
    }
    let kernel = OcctKernel;
    // `mcp` gives each tool call its own window, `view` each evaluation.
    let _window =
        (!matches!(a.first(), Some(&"mcp" | &"view"))).then(|| deadline::Scope::start(limit));
    let result = match a.as_slice() {
        ["eval", file, rest @ ..] => {
            let part = match rest {
                [] => None,
                ["--part", v] => Some(*v),
                _ => return usage(&format!("unexpected arguments {rest:?}")),
            };
            load_part(&kernel, file, part)
                .map(|(_, obs)| println!("{obs}"))
                .map_err(|e| {
                    // The warnings come last: they often explain the error.
                    let warnings = cad_lang::warning_lines(&e.warnings);
                    match e.last_part {
                        Some(p) => format!(
                            "{}\ninspect: cad inspect {} --part {p}{warnings}",
                            e.message,
                            shell_word(file)
                        ),
                        None => e.message + &warnings,
                    }
                })
        }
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
            load_part(&kernel, file, part)
                .map_err(|e| e.message)
                .and_then(|(s, _)| {
                    let model = s.model().expect("a model is committed");
                    inspect_part(&kernel, model, part, select)
                        .map(|t| print!("{t}"))
                        .map_err(|e| format!("{file}: {e}"))
                })
        }
        ["export", file, out, rest @ ..] => {
            let mut part = None;
            let mut view = "iso";
            let mut step_check = true;
            let mut tolerance = None;
            let mut angle = None;
            let mut opts = rest;
            loop {
                match opts {
                    [] => break,
                    ["--part", v, more @ ..] => {
                        part = Some(*v);
                        opts = more;
                    }
                    ["--view", v, more @ ..] => {
                        view = v;
                        opts = more;
                    }
                    ["--no-step-check", more @ ..] => {
                        step_check = false;
                        opts = more;
                    }
                    ["--tolerance", v, more @ ..] => {
                        tolerance = Some(*v);
                        opts = more;
                    }
                    ["--angle", v, more @ ..] => {
                        angle = Some(*v);
                        opts = more;
                    }
                    _ => return usage(&format!("unexpected arguments {rest:?}")),
                }
            }
            layout(view).and_then(|lay| {
                let mesh = mesh_options(tolerance, angle, "--")?;
                check_mesh_format(Path::new(out), mesh)?;
                let (s, _) = load_part(&kernel, file, part).map_err(|e| e.message)?;
                let shape = s.model().expect("a model is committed").result();
                let report = export_with(&kernel, shape, Path::new(out), lay, step_check, mesh)?;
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
                let (s, _) = load_part(&kernel, file, None).map_err(|e| e.message)?;
                let shape = s.model().expect("a model is committed").result();
                let r = slice::slice(&kernel, shape, &slicer, &presets, Path::new(out), limit)?;
                print!("{r}");
                Ok(())
            })
        }
        ["spec", topics @ ..] => spec_topics(topics).map(|t| print!("{t}")),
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
        ["view", file, rest @ ..] => view::run(file, rest, limit),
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

/// The usage of `cmd`: its entries in [`USAGE`] (`skills` has two) and the `--timeout` line.
/// `None`: no such command.
fn command_usage(cmd: &str) -> Option<String> {
    let (head, commands) = USAGE.split_once("commands:\n")?;
    let mut text = String::new();
    let mut inside = false;
    for line in commands.lines() {
        // An entry starts at 2 spaces; its description lines are indented deeper.
        if let Some(entry) = line.strip_prefix("  ").filter(|l| !l.starts_with(' ')) {
            inside = entry.split_whitespace().next() == Some(cmd);
            if inside {
                text.push_str(&format!("usage: cad {entry}\n"));
            }
        } else if inside {
            text.push_str(&format!("{line}\n"));
        }
    }
    let timeout = head.lines().find(|l| l.starts_with("--timeout"))?;
    (!text.is_empty()).then(|| text + timeout)
}

/// `text` as one word of a POSIX shell command line, quoted only when it needs quotes.
fn shell_word(text: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "/._-+=:,@%".contains(c);
    if !text.is_empty() && text.chars().all(plain) {
        text.to_string()
    } else {
        format!("'{}'", text.replace('\'', "'\\''"))
    }
}

/// Reads `file` and evaluates it in a new session, with `part` only up to that part
/// ([`Session::eval_part`]); returns the session and the observation. Statements left out
/// are reported on stderr, so stdout is the text of the shorter program. Error messages
/// start with the file name.
fn load_part<'k>(
    kernel: &'k OcctKernel,
    file: &str,
    part: Option<&str>,
) -> Result<(Session<'k, OcctKernel>, String), PartEvalError> {
    let src = std::fs::read_to_string(file).map_err(|e| PartEvalError {
        message: format!("{file}: cannot read the model file: {e}."),
        last_part: None,
        warnings: Vec::new(),
    })?;
    let mut session = Session::new(kernel);
    let obs = session.eval_part(&src, part).map_err(|e| PartEvalError {
        message: format!("{file}: {}", e.message),
        ..e
    })?;
    let model = session.model().expect("a model is committed");
    if model.left_out > 0 {
        eprintln!(
            "note: evaluated only up to `{}`; {} later statement{} left out and not checked",
            model.result_name,
            model.left_out,
            if model.left_out == 1 { "" } else { "s" }
        );
    }
    Ok((session, obs))
}
