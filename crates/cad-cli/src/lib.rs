//! Thin surfaces over a cadai session: the `cad` command line and the stdio MCP server.

pub mod mcp;
pub mod skills;

use std::path::Path;

use cad_core::observe::{fixed, num};
use cad_kernel::preview::{encode_png, render, Layout, View};
use cad_kernel::{export, Kernel, KernelError, Mesh, OcctKernel, SubShape};
use cad_lang::Session;

/// The language reference.
pub const SPEC: &str = include_str!("../../../grammar/cad.ebnf");

/// Command-line help.
pub const USAGE: &str = "\
usage: cad <command> [args]
commands:
  eval <file.cad>                     evaluate a model, print its observation
  inspect <file.cad>                  list the faces and edges of the result part with tags
  export <file.cad> <out> [--view V]  write the result part; format from the extension:
                                      .step/.stp, .stl, .glb, .png (V: front, top, right,
                                      iso, sheet; default iso)
  spec                                print the language reference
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
            Some("glb") => Ok(Format::Glb),
            Some("png") => Ok(Format::Png),
            other => Err(format!(
                "cannot export to `{}`: unknown file extension {}. Hint: use one of .step \
                 (or .stp), .stl, .glb, .png.",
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

/// Triangle mesh of `shape` with a tolerance of 1e-3 of its bounding-box diagonal.
fn mesh<K: Kernel>(kernel: &K, shape: &K::Shape) -> Result<Mesh, KernelError> {
    let b = kernel.metrics(shape)?.bbox;
    let diag = (0..3)
        .map(|i| (b.max[i] - b.min[i]).powi(2))
        .sum::<f64>()
        .sqrt();
    kernel.mesh(shape, (diag * 1e-3).max(1e-6))
}

/// PNG preview of `shape`.
pub fn preview<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    layout: Layout,
) -> Result<Vec<u8>, KernelError> {
    encode_png(&render(&mesh(kernel, shape)?, layout, PREVIEW_PX)?)
}

/// Writes `shape` to `path` in the format of its extension; `layout` applies to PNG.
pub fn export_to<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    path: &Path,
    layout: Layout,
) -> Result<(), String> {
    let format = Format::of(path)?;
    let r = match format {
        Format::Step => kernel.export_step(shape, path),
        Format::Stl => mesh(kernel, shape).and_then(|m| export::write_stl(&m, path)),
        Format::Glb => mesh(kernel, shape).and_then(|m| export::write_glb(&m, path)),
        Format::Png => mesh(kernel, shape)
            .and_then(|m| cad_kernel::preview::write_png(&m, layout, PREVIEW_PX, path)),
    };
    r.map_err(|e| e.to_string())
}

/// Faces and edges of `shape`, one line each: kind, tags, size, center, and the axis data
/// of the kind (normal, direction, radius, axis).
pub fn inspect<K: Kernel>(kernel: &K, shape: &K::Shape) -> Result<String, KernelError> {
    let b = kernel.metrics(shape)?.bbox;
    let scale = (0..3).fold(0.0_f64, |a, i| a.max(b.max[i] - b.min[i]));
    let faces = kernel.faces(shape)?;
    let edges = kernel.edges(shape)?;
    let mut out = format!("faces {}\n", faces.len());
    for (i, f) in faces.iter().enumerate() {
        out.push_str(&item('f', i, f, "area", scale));
    }
    out.push_str(&format!("edges {}\n", edges.len()));
    for (i, e) in edges.iter().enumerate() {
        out.push_str(&item('e', i, e, "length", scale));
    }
    Ok(out)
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
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let kernel = OcctKernel;
    let result = match a.as_slice() {
        ["eval", file] => load(&kernel, file).map(|(_, obs)| println!("{obs}")),
        ["inspect", file] => load(&kernel, file).and_then(|(s, _)| {
            let shape = s.model().expect("a model is committed").result();
            inspect(&kernel, shape)
                .map(|t| print!("{t}"))
                .map_err(|e| format!("{file}: {e}"))
        }),
        ["export", file, out, rest @ ..] => {
            let view = match rest {
                [] => Ok("iso"),
                ["--view", v] => Ok(*v),
                _ => return usage(&format!("unexpected arguments {rest:?}")),
            };
            view.and_then(layout).and_then(|lay| {
                Format::of(Path::new(out))?;
                let (s, _) = load(&kernel, file)?;
                let shape = s.model().expect("a model is committed").result();
                export_to(&kernel, shape, Path::new(out), lay)?;
                println!("wrote {out}");
                Ok(())
            })
        }
        ["spec"] => {
            print!("{SPEC}");
            Ok(())
        }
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
            mcp::serve(stdin, stdout).map_err(|e| format!("MCP server I/O error: {e}"))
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
