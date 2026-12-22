//! `cad slice`: G-code from a part through an installed slicer CLI (OrcaSlicer, Bambu Studio
//! or PrusaSlicer), run as a child process with a time limit. cadai passes only the presets
//! the user names (system presets by name, or profile files) and never adds print settings
//! of its own.

mod bambu;
mod bgcode;
mod prusa;

pub use bambu::{bambu_preset, parse_bambu_gcode};
pub use prusa::{parse_prusa_gcode, parse_prusa_output};

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use cad_kernel::preview::{Layout, View};
use cad_kernel::Kernel;
use serde_json::{json, Value};

/// The error when no slicer is found.
const NO_SLICER: &str = "no slicer found. `cad slice` runs OrcaSlicer, Bambu Studio or \
     PrusaSlicer (searched in that order). Install one: OrcaSlicer: macOS `brew install --cask \
     orcaslicer`, Linux and Windows https://github.com/OrcaSlicer/OrcaSlicer/releases; Bambu \
     Studio: macOS `brew install --cask bambu-studio`, Linux and Windows \
     https://github.com/bambulab/BambuStudio/releases; PrusaSlicer: macOS `brew install --cask \
     prusaslicer`, Linux and Windows https://github.com/prusa3d/PrusaSlicer/releases. cadai \
     looks on PATH for `orca-slicer`, `OrcaSlicer`, `bambu-studio`, `BambuStudio`, \
     `prusa-slicer` and `PrusaSlicer`, and for the macOS apps in /Applications and \
     ~/Applications. Hint: set CADAI_SLICER to the slicer executable if it is somewhere else.";

/// File names inside the work directory.
const LOG: &str = "slicer.log";
const STDOUT: &str = "slicer.stdout";
const OUT_DIR: &str = "out";
const JOB_3MF: &str = "out.gcode.3mf";
const PLATE_GCODE: &str = "plate_1.gcode";
const PLATE_STATS: &str = "plate_1.statistics.json";

/// The time `--help` may take when it identifies a slicer binary; none while
/// [`cad_kernel::deadline::limits_lifted`].
const HELP_LIMIT: Duration = Duration::from_secs(20);

/// The slicers `cad slice` can run, in search order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Orca,
    Bambu,
    Prusa,
}

impl Kind {
    /// All kinds in search order.
    pub const ALL: [Kind; 3] = [Kind::Orca, Kind::Bambu, Kind::Prusa];

    /// The product name.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Orca => "OrcaSlicer",
            Kind::Bambu => "Bambu Studio",
            Kind::Prusa => "PrusaSlicer",
        }
    }

    /// Executable names of the CLI on PATH.
    fn cli_names(self) -> [&'static str; 2] {
        match self {
            Kind::Orca => ["orca-slicer", "OrcaSlicer"],
            Kind::Bambu => ["bambu-studio", "BambuStudio"],
            Kind::Prusa => ["prusa-slicer", "PrusaSlicer"],
        }
    }

    /// The CLI inside the macOS app, relative to an Applications directory.
    fn app(self) -> &'static str {
        match self {
            Kind::Orca => "OrcaSlicer.app/Contents/MacOS/OrcaSlicer",
            Kind::Bambu => "BambuStudio.app/Contents/MacOS/BambuStudio",
            Kind::Prusa => "PrusaSlicer.app/Contents/MacOS/PrusaSlicer",
        }
    }

    /// The kind a binary name or a `--help` line names, if any.
    fn named_in(text: &str) -> Option<Kind> {
        let t = text.to_ascii_lowercase();
        if t.contains("orca") {
            Some(Kind::Orca)
        } else if t.contains("bambu") {
            Some(Kind::Bambu)
        } else if t.contains("prusa") {
            Some(Kind::Prusa)
        } else {
            None
        }
    }

    /// Whether `dir` holds the system presets of this slicer: packed `<Vendor>.opc` bundles
    /// (OrcaSlicer), `<Vendor>.json` indexes next to `<Vendor>/` (Bambu Studio), or
    /// `<Vendor>.ini` bundles (PrusaSlicer).
    fn has_presets(self, dir: &Path) -> bool {
        match self {
            Kind::Orca => bundles(dir).is_some_and(|b| !b.is_empty()),
            Kind::Bambu => !bambu::vendor_indexes(dir).is_empty(),
            Kind::Prusa => !prusa::vendor_bundles(dir).is_empty(),
        }
    }
}

/// The kind of the slicer `exe`: from its file name, else from the first line of its
/// `--help` output.
pub fn kind_of(exe: &Path) -> Result<Kind, String> {
    let name = exe.file_name().unwrap_or_default().to_string_lossy();
    if let Some(k) = Kind::named_in(&name) {
        return Ok(k);
    }
    let help = help_line(exe);
    help.as_deref().and_then(Kind::named_in).ok_or_else(|| {
        format!(
            "cannot tell which slicer `{}` is: neither its name nor the first line of its \
                 `--help` output ({}) names OrcaSlicer, Bambu Studio or PrusaSlicer. Hint: \
                 `cad slice` runs only these three slicers; give the executable of one of them.",
            exe.display(),
            help.as_deref()
                .map_or("none".to_string(), |h| format!("`{h}`"))
        )
    })
}

/// The first non-empty line `exe --help` prints, or `None` if it cannot run or takes longer
/// than [`HELP_LIMIT`].
fn help_line(exe: &Path) -> Option<String> {
    let work = WorkDir::new().ok()?;
    let out_path = work.0.join("help.txt");
    let out = File::create(&out_path).ok()?;
    let err = out.try_clone().ok()?;
    let mut child = Command::new(exe)
        .arg("--help")
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if cad_kernel::deadline::limits_lifted() || start.elapsed() < HELP_LIMIT => {
                std::thread::sleep(Duration::from_millis(20))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
    let text = std::fs::read(&out_path).ok()?;
    String::from_utf8_lossy(&text)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string)
}

/// An installed slicer CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slicer {
    /// The executable.
    pub exe: PathBuf,
    /// Which slicer it is.
    pub kind: Kind,
    /// The directory with the slicer's system presets, if found next to the executable.
    pub profiles: Option<PathBuf>,
}

impl Slicer {
    /// The slicer `kind` at `exe`, with the system presets of its install if they are found.
    fn at(exe: PathBuf, kind: Kind) -> Slicer {
        let real = std::fs::canonicalize(&exe).unwrap_or_else(|_| exe.clone());
        let share = match kind {
            Kind::Orca => "OrcaSlicer",
            Kind::Bambu => "BambuStudio",
            Kind::Prusa => "PrusaSlicer",
        };
        let profiles = real.parent().and_then(|bin| {
            [
                bin.join("../Resources/profiles"),
                bin.join("resources/profiles"),
                bin.join("../resources/profiles"),
                bin.join(format!("../share/{share}/resources/profiles")),
                bin.join(format!("../share/{share}/profiles")),
            ]
            .into_iter()
            .find(|d| kind.has_presets(d))
            .map(|d| std::fs::canonicalize(&d).unwrap_or(d))
        });
        Slicer {
            exe,
            kind,
            profiles,
        }
    }

    fn name(&self) -> String {
        self.exe.display().to_string()
    }
}

/// The packed preset bundles (`*.opc` files) in `dir`, or `None` if `dir` is not readable.
fn bundles(dir: &Path) -> Option<Vec<PathBuf>> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "opc"))
        .collect();
    found.sort();
    Some(found)
}

/// Places where the slicer installs put their CLI when it is not on PATH, in search order.
pub fn default_locations() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME");
    let mut l = Vec::new();
    for kind in Kind::ALL {
        l.push(Path::new("/Applications").join(kind.app()));
        if let Some(home) = &home {
            l.push(Path::new(home).join("Applications").join(kind.app()));
        }
    }
    l
}

/// The first installed slicer of `kind`: one of its CLI names in `path_var` (a PATH value),
/// else the first existing file of `locations` whose name is of `kind`.
pub fn find_slicer_of(
    kind: Kind,
    path_var: Option<&OsStr>,
    locations: &[PathBuf],
) -> Option<Slicer> {
    let on_path = path_var
        .into_iter()
        .flat_map(std::env::split_paths)
        .filter(|d| !d.as_os_str().is_empty())
        .flat_map(|d| kind.cli_names().map(|n| d.join(n)));
    let installed = locations
        .iter()
        .filter(|p| {
            Kind::named_in(&p.file_name().unwrap_or_default().to_string_lossy()) == Some(kind)
        })
        .cloned();
    on_path
        .chain(installed)
        .find(|p| p.is_file())
        .map(|p| Slicer::at(p, kind))
}

/// Finds the slicer: `override_exe` (the value of `CADAI_SLICER`) if given, else the first
/// installed OrcaSlicer, Bambu Studio, PrusaSlicer (in that order; each on `path_var`, a
/// PATH value, else in `locations`).
pub fn find_slicer(
    override_exe: Option<&OsStr>,
    path_var: Option<&OsStr>,
    locations: &[PathBuf],
) -> Result<Slicer, String> {
    if let Some(o) = override_exe {
        let exe = PathBuf::from(o);
        if !exe.is_file() {
            return Err(format!(
                "CADAI_SLICER names `{}`, which is not a file. Hint: set CADAI_SLICER to the \
                 slicer executable (macOS: \
                 /Applications/OrcaSlicer.app/Contents/MacOS/OrcaSlicer), or unset it to \
                 search PATH.",
                exe.display()
            ));
        }
        let kind = kind_of(&exe).map_err(|e| format!("CADAI_SLICER: {e}"))?;
        return Ok(Slicer::at(exe, kind));
    }
    Kind::ALL
        .into_iter()
        .find_map(|k| find_slicer_of(k, path_var, locations))
        .ok_or_else(|| NO_SLICER.to_string())
}

/// Finds the slicer from the process environment: `CADAI_SLICER`, `PATH` and
/// [`default_locations`].
pub fn find_installed() -> Result<Slicer, String> {
    let over = std::env::var_os("CADAI_SLICER");
    let path = std::env::var_os("PATH");
    find_slicer(over.as_deref(), path.as_deref(), &default_locations())
}

/// The presets of one slice. Each is a system preset name or a path of a profile file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Presets {
    pub printer: String,
    pub process: Option<String>,
    pub filaments: Vec<String>,
}

/// Kind of the sliced output file, from its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Output {
    /// `.gcode.3mf`: the project 3MF with the G-code inside (Bambu/Orca print job).
    GcodeThreeMf,
    /// `.gcode`: plain G-code.
    Gcode,
    /// `.bgcode`: binary G-code (PrusaSlicer).
    Bgcode,
}

impl Output {
    /// Kind of `path` by its name (case-insensitive).
    pub fn of(path: &Path) -> Result<Output, String> {
        let name = path.to_string_lossy().to_ascii_lowercase();
        if name.ends_with(".gcode.3mf") {
            Ok(Output::GcodeThreeMf)
        } else if name.ends_with(".gcode") {
            Ok(Output::Gcode)
        } else if name.ends_with(".bgcode") {
            Ok(Output::Bgcode)
        } else {
            Err(format!(
                "cannot slice to `{}`: the output name must end in .gcode.3mf (print job \
                 with the G-code inside; OrcaSlicer, Bambu Studio), .gcode (plain G-code) or \
                 .bgcode (binary G-code; PrusaSlicer)",
                path.display()
            ))
        }
    }
}

/// `value` as a profile file: `Some` absolute path of an existing file, `None` for a
/// system preset name, an error for a missing file with a profile extension. `option`
/// names the command-line option in errors.
fn profile_file(value: &str, option: &str) -> Result<Option<PathBuf>, String> {
    let given = Path::new(value);
    if given.is_file() {
        return std::path::absolute(given)
            .map(Some)
            .map_err(|e| format!("{option}: cannot resolve the path `{value}`: {e}"));
    }
    let lower = value.to_ascii_lowercase();
    if lower.ends_with(".json") || lower.ends_with(".ini") {
        return Err(format!(
            "{option}: the profile file `{value}` does not exist. Hint: give an existing \
             profile file, or the exact name of a system preset of the slicer."
        ));
    }
    Ok(None)
}

/// The file to pass to OrcaSlicer for preset `value` of `ty` (`machine`, `process`,
/// `filament`): an existing file as given, else a new file `file` that names the system
/// preset `value`.
fn orca_preset_file(value: &str, ty: &str, file: PathBuf, option: &str) -> Result<PathBuf, String> {
    if let Some(given) = profile_file(value, option)? {
        return Ok(given);
    }
    let preset = json!({"type": ty, "name": value, "from": "system", "inherits": ""});
    write(&file, &format!("{preset}\n"))?;
    Ok(file)
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| format!("cannot write `{}`: {e}", path.display()))
}

fn join_paths(paths: &[PathBuf]) -> OsString {
    let mut s = OsString::new();
    for (i, p) in paths.iter().enumerate() {
        if i > 0 {
            s.push(";");
        }
        s.push(p);
    }
    s
}

#[cfg(unix)]
fn link(from: &Path, to: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(from, to)
}

#[cfg(not(unix))]
fn link(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::copy(from, to).map(|_| ())
}

fn io_error(p: &Path, e: std::io::Error) -> String {
    format!("cannot prepare `{}`: {e}", p.display())
}

/// The error for a binary G-code output with a slicer that cannot write it.
fn no_bgcode(kind: Kind) -> String {
    format!(
        "{} cannot write binary G-code (.bgcode); only PrusaSlicer can. Hint: slice to \
         .gcode.3mf (print job) or .gcode (plain G-code).",
        kind.label()
    )
}

/// Prepares the slicer run in the directory `work` (absolute) for the part file `input`
/// (3MF for OrcaSlicer and Bambu Studio, STL for PrusaSlicer): writes the preset files and
/// data directory the slicer needs, and returns the slicer arguments. The slicer writes its
/// files into `work/out`; OrcaSlicer writes its log to `work/slicer.log`.
pub fn prepare(
    slicer: &Slicer,
    presets: &Presets,
    work: &Path,
    input: &Path,
    output: Output,
) -> Result<Vec<OsString>, String> {
    match slicer.kind {
        Kind::Orca => prepare_orca(slicer, presets, work, input, output),
        Kind::Bambu => bambu::prepare(slicer, presets, work, input, output),
        Kind::Prusa => prusa::prepare(slicer, presets, work, input, output),
    }
}

fn prepare_orca(
    slicer: &Slicer,
    presets: &Presets,
    work: &Path,
    input: &Path,
    output: Output,
) -> Result<Vec<OsString>, String> {
    if output == Output::Bgcode {
        return Err(no_bgcode(slicer.kind));
    }
    let mut settings = vec![orca_preset_file(
        &presets.printer,
        "machine",
        work.join("printer.json"),
        "--printer",
    )?];
    if let Some(process) = &presets.process {
        settings.push(orca_preset_file(
            process,
            "process",
            work.join("process.json"),
            "--process",
        )?);
    }
    let filaments = presets
        .filaments
        .iter()
        .enumerate()
        .map(|(i, f)| {
            orca_preset_file(
                f,
                "filament",
                work.join(format!("filament_{}.json", i + 1)),
                "--filament",
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let out_dir = work.join(OUT_DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_error(&out_dir, e))?;

    let mut args: Vec<OsString> = vec![
        "--debug".into(),
        "2".into(),
        "--logfile".into(),
        work.join(LOG).into(),
    ];
    if let Some(profiles) = &slicer.profiles {
        // The slicer resolves system preset names only in the bundles of `<datadir>/system`.
        let data = work.join("data");
        let system = data.join("system");
        std::fs::create_dir_all(&system).map_err(|e| io_error(&system, e))?;
        for b in bundles(profiles).unwrap_or_default() {
            let to = system.join(b.file_name().unwrap_or_default());
            link(&b, &to).map_err(|e| io_error(&to, e))?;
        }
        args.extend(["--datadir".into(), data.into()]);
    }
    args.extend(["--load-settings".into(), join_paths(&settings)]);
    if !filaments.is_empty() {
        args.extend(["--load-filaments".into(), join_paths(&filaments)]);
    }
    args.extend([
        "--slice".into(),
        "0".into(),
        "--export-statistics".into(),
        "--outputdir".into(),
        out_dir.into(),
    ]);
    if output == Output::GcodeThreeMf {
        args.extend(["--export-3mf".into(), JOB_3MF.into()]);
    }
    args.push(input.into());
    Ok(args)
}

/// Totals of one sliced plate.
#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    /// Estimated print time in seconds.
    pub time_s: f64,
    pub layers: u64,
    /// Filament length in mm, all filaments.
    pub length_mm: f64,
    /// Filament volume in mm³, all filaments.
    pub volume_mm3: f64,
    /// Filament weight in g, all filaments.
    pub weight_g: f64,
}

/// Reads OrcaSlicer's `plate_<N>.statistics.json`.
pub fn parse_statistics(text: &str) -> Result<Stats, String> {
    let v: Value = serde_json::from_str(text)
        .map_err(|e| format!("cannot read the slicer statistics: {e}"))?;
    let summary = v
        .get("summary")
        .ok_or("the slicer statistics have no `summary`")?;
    let num = |key: &str| {
        summary
            .get(key)
            .and_then(Value::as_f64)
            .ok_or_else(|| format!("the slicer statistics have no number `summary.{key}`"))
    };
    let length_mm = summary
        .get("filaments")
        .and_then(Value::as_array)
        .ok_or("the slicer statistics have no list `summary.filaments`")?
        .iter()
        .map(|f| f.get("length").and_then(Value::as_f64).unwrap_or(0.0))
        .sum();
    Ok(Stats {
        time_s: num("time")?,
        layers: summary
            .get("layer_count")
            .and_then(Value::as_u64)
            .ok_or("the slicer statistics have no count `summary.layer_count`")?,
        length_mm,
        volume_mm3: num("volume")?,
        weight_g: num("weight")?,
    })
}

/// A time written as `1d 2h 3m 4s` (any of the parts, in this order) in seconds.
fn parse_dhms(text: &str) -> Option<f64> {
    let mut total = 0.0;
    let mut any = false;
    for part in text.split_whitespace() {
        let (num, unit) = part.split_at(part.len().checked_sub(1)?);
        let n: f64 = num.parse().ok()?;
        total += n * match unit {
            "d" => 86400.0,
            "h" => 3600.0,
            "m" => 60.0,
            "s" => 1.0,
            _ => return None,
        };
        any = true;
    }
    any.then_some(total)
}

/// What the slicer log says.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Log {
    /// Slicer name and version, e.g. `OrcaSlicer 2.5.4`.
    pub version: Option<String>,
    /// One entry per warning, continuation lines joined with a space.
    pub warnings: Vec<String>,
    /// One entry per error, continuation lines joined with a space.
    pub errors: Vec<String>,
}

/// `line` without a leading Boost.Log prefix (`[time] [thread] [level] [place] `), and
/// whether it had one.
fn strip_log_prefix(line: &str) -> (bool, &str) {
    let mut rest = line;
    let mut groups = 0;
    while groups < 4 {
        let Some(after) = rest.strip_prefix('[') else {
            break;
        };
        let Some(end) = after.find(']') else {
            break;
        };
        rest = after[end + 1..].trim_start();
        groups += 1;
    }
    if groups >= 3 {
        (true, rest)
    } else {
        (false, line)
    }
}

/// Reads the log of OrcaSlicer (`--debug 2 --logfile`) or the console output of Bambu
/// Studio (`--debug 2`, Boost.Log lines).
pub fn parse_log(text: &str) -> Log {
    enum Kind {
        Warning,
        Error,
    }
    fn push(log: &mut Log, record: Option<(Kind, String)>) {
        match record {
            Some((Kind::Warning, t)) => log.warnings.push(t),
            Some((Kind::Error, t)) => log.errors.push(t),
            None => {}
        }
    }
    let mut log = Log::default();
    let mut record: Option<(Kind, String)> = None;
    // In console output (Boost.Log lines) a line without the prefix is other program output,
    // not the continuation of a log record.
    let mut console = false;
    for line in text.lines().map(str::trim) {
        let (prefixed, line) = strip_log_prefix(line);
        console |= prefixed;
        if let Some(rest) = line.strip_prefix("cli mode, Current ") {
            push(&mut log, record.take());
            log.version = Some(rest.replacen(" Version ", " ", 1));
        } else if line.starts_with("got warnings: ") || line.contains("slicing warnings: ") {
            push(&mut log, record.take());
            let (_, t) = line.split_once("warnings: ").unwrap_or_default();
            record = Some((Kind::Warning, t.trim().to_string()));
        } else if line.starts_with("got error") {
            push(&mut log, record.take());
            let t = line.split_once(": ").map_or(line, |(_, t)| t);
            record = Some((Kind::Error, t.trim().to_string()));
        } else if prefixed {
            // Another log record ends the open one.
            push(&mut log, record.take());
        } else if !line.is_empty() && !console {
            if let Some((_, t)) = record.as_mut() {
                t.push(' ');
                t.push_str(line);
            }
        }
    }
    push(&mut log, record);
    log
}

/// `1753` s → `29m 13s`; hours when the time reaches one.
fn duration(seconds: f64) -> String {
    let s = seconds.max(0.0).round() as u64;
    let (h, m, s) = (s / 3600, s % 3600 / 60, s % 60);
    if h > 0 {
        format!("{h}h {m}m {s}s")
    } else if m > 0 {
        format!("{m}m {s}s")
    } else {
        format!("{s}s")
    }
}

/// The observation of a finished slice.
pub fn report(stats: &Stats, log: &Log, presets: &Presets, out: &Path) -> String {
    let mut r = format!("sliced {}", out.display());
    if let Some(v) = &log.version {
        r.push_str(&format!(" with {v}"));
    }
    r.push_str(&format!(
        ": time {}, filament {:.2} g, {:.2} m, {:.2} cm³, layers {}\n",
        duration(stats.time_s),
        stats.weight_g,
        stats.length_mm / 1000.0,
        stats.volume_mm3 / 1000.0,
        stats.layers
    ));
    r.push_str(&format!("presets: printer `{}`", presets.printer));
    if let Some(p) = &presets.process {
        r.push_str(&format!(", process `{p}`"));
    }
    if !presets.filaments.is_empty() {
        let list: Vec<String> = presets.filaments.iter().map(|f| format!("`{f}`")).collect();
        let word = if list.len() == 1 {
            "filament"
        } else {
            "filaments"
        };
        r.push_str(&format!(", {word} {}", list.join(", ")));
    }
    r.push('\n');
    if presets.process.is_none() {
        r.push_str(
            "note: no --process: the slicer used its built-in process settings (layer \
             height, walls, infill). Hint: pass --process with a system process preset \
             of this printer.\n",
        );
    }
    if presets.filaments.is_empty() {
        r.push_str(
            "note: no --filament: the slicer used its built-in filament settings. Hint: \
             pass --filament with a system filament preset of this printer.\n",
        );
    }
    for w in &log.warnings {
        r.push_str(&format!("warning: {w}\n"));
    }
    r
}

/// A temporary work directory, removed on drop.
struct WorkDir(PathBuf);

impl WorkDir {
    fn new() -> Result<WorkDir, String> {
        static COUNT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir =
            std::env::temp_dir().join(format!("cadai-slice-{}-{nanos}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir)
            .map_err(|e| format!("cannot create the work directory `{}`: {e}", dir.display()))?;
        let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
        Ok(WorkDir(dir))
    }
}

impl Drop for WorkDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The preset names of `presets` for an error hint.
fn preset_list(presets: &Presets) -> String {
    let mut l = vec![format!("printer `{}`", presets.printer)];
    if let Some(p) = &presets.process {
        l.push(format!("process `{p}`"));
    }
    l.extend(presets.filaments.iter().map(|f| format!("filament `{f}`")));
    l.join(", ")
}

/// The presets of `presets` that are profile files with a non-empty `inherits`:
/// (option, file, inherited preset).
fn inheriting_files(presets: &Presets) -> Vec<(&'static str, &str, String)> {
    let mut all = vec![("--printer", presets.printer.as_str())];
    all.extend(presets.process.iter().map(|p| ("--process", p.as_str())));
    all.extend(presets.filaments.iter().map(|f| ("--filament", f.as_str())));
    all.into_iter()
        .filter_map(|(option, value)| {
            let text = std::fs::read_to_string(value).ok()?;
            let v: Value = serde_json::from_str(&text).ok()?;
            let parent = v.get("inherits")?.as_str()?.to_string();
            (!parent.is_empty()).then_some((option, value, parent))
        })
        .collect()
}

/// The last 20 non-empty lines of the slicer console output, each as `slicer: <line>`.
fn console_tail(text: &str) -> String {
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(20)..]
        .iter()
        .map(|l| format!("\nslicer: {l}"))
        .collect()
}

/// Slices `shape` with `slicer` and `presets` into `out`; the slicer gets `limit` of wall
/// time. Returns the observation.
pub fn slice<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    slicer: &Slicer,
    presets: &Presets,
    out: &Path,
    limit: Duration,
) -> Result<String, String> {
    let output = Output::of(out)?;
    let out_dir = match out.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    if !out_dir.is_dir() {
        return Err(format!(
            "cannot slice to `{}`: the directory `{}` does not exist. Hint: create it first.",
            out.display(),
            out_dir.display()
        ));
    }
    let work = WorkDir::new()?;
    let work = work.0.as_path();
    // PrusaSlicer keeps the position of a 3MF object but places a mesh file on the bed.
    let input = work.join(match slicer.kind {
        Kind::Prusa => "part.stl",
        Kind::Orca | Kind::Bambu => "part.3mf",
    });
    crate::export_to(kernel, shape, &input, Layout::Single(View::Iso), false)?;
    let args = prepare(slicer, presets, work, &input, output)?;

    // Output goes to a file, not a pipe: a process the slicer leaves behind must not hold
    // a pipe of `cad` open.
    let stdout_path = work.join(STDOUT);
    let stdout = File::create(&stdout_path)
        .map_err(|e| format!("cannot create `{}`: {e}", stdout_path.display()))?;
    let stderr = stdout
        .try_clone()
        .map_err(|e| format!("cannot create `{}`: {e}", stdout_path.display()))?;
    let mut child = Command::new(&slicer.exe)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(stdout)
        .stderr(stderr)
        .spawn()
        .map_err(|e| format!("cannot start the slicer `{}`: {e}", slicer.name()))?;
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if start.elapsed() >= limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "the slicer `{}` did not finish within {} s and was stopped. Hint: \
                     give it more time with --timeout <seconds>.",
                    slicer.name(),
                    limit.as_secs_f64()
                ));
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(20)),
            Err(e) => return Err(format!("cannot wait for the slicer: {e}")),
        }
    };
    let console =
        String::from_utf8_lossy(&std::fs::read(&stdout_path).unwrap_or_default()).into_owned();
    let mut log = match slicer.kind {
        Kind::Orca => parse_log(&std::fs::read_to_string(work.join(LOG)).unwrap_or_default()),
        Kind::Bambu => parse_log(&console),
        Kind::Prusa => parse_prusa_output(&console),
    };
    if !status.success() {
        let mut msg = format!("the slicer `{}` failed ({status}).", slicer.name());
        if log.errors.is_empty() {
            msg.push_str(&console_tail(&console));
        }
        for e in &log.errors {
            msg.push_str(&format!("\nslicer error: {e}"));
        }
        msg.push_str(&format!(
            "\nHint: check the presets ({}): each must be the exact name of a system preset \
             of {} (as in its preset lists) or a profile file.",
            preset_list(presets),
            slicer.kind.label()
        ));
        if slicer.kind == Kind::Orca {
            msg.push_str(
                " The slicer ignores a name that is not one of its system presets and then \
                 fails on its built-in settings.",
            );
            for (option, file, parent) in inheriting_files(presets) {
                msg.push_str(&format!(
                    "\nHint: the profile file `{file}` inherits the system preset `{parent}`; \
                     the slicer CLI cannot load a profile that inherits. Pass `{option} \
                     \"{parent}\"`, or a full profile without `inherits`."
                ));
            }
        }
        return Err(msg);
    }
    let out_files = work.join(OUT_DIR);
    let (stats, produced) = match slicer.kind {
        Kind::Orca => {
            let stats = std::fs::read_to_string(out_files.join(PLATE_STATS)).map_err(|e| {
                format!(
                    "the slicer finished but wrote no statistics (`{PLATE_STATS}`): {e}. \
                     Hint: `cad slice` needs an OrcaSlicer with --export-statistics (2.5 or \
                     newer)."
                )
            })?;
            (parse_statistics(&stats)?, plate_output(&out_files, output))
        }
        Kind::Bambu => {
            let gcode = gcode_output(&out_files.join(PLATE_GCODE), &console)?;
            let (stats, version) = parse_bambu_gcode(&String::from_utf8_lossy(&gcode))?;
            log.version = log.version.or(version);
            (stats, plate_output(&out_files, output))
        }
        Kind::Prusa => {
            let produced = prusa::output_file(work, output);
            let gcode = gcode_output(&produced, &console)?;
            let (stats, version) = parse_prusa_gcode(&gcode)?;
            log.version = version.or(log.version);
            (stats, produced)
        }
    };
    std::fs::copy(&produced, out).map_err(|e| {
        format!(
            "cannot write `{}` from the slicer output `{}`: {e}",
            out.display(),
            produced.display()
        )
    })?;
    Ok(report(&stats, &log, presets, out))
}

/// The file OrcaSlicer or Bambu Studio writes for `output` into `out_files`.
fn plate_output(out_files: &Path, output: Output) -> PathBuf {
    out_files.join(match output {
        Output::GcodeThreeMf => JOB_3MF,
        Output::Gcode | Output::Bgcode => PLATE_GCODE,
    })
}

/// The G-code file the slicer wrote, or an error with its console output.
fn gcode_output(path: &Path, console: &str) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|_| {
        format!(
            "the slicer finished but wrote no G-code.{} Hint: the part may be outside the \
             printer's bed, or empty for the slicer; check its size against the printer.",
            console_tail(console)
        )
    })
}
