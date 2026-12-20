//! `cad slice`: G-code from a part through an installed slicer CLI (OrcaSlicer), run as a
//! child process with a time limit. cadai passes only the presets the user names (system
//! presets by name, or profile files) and never adds print settings of its own.

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use cad_kernel::preview::{Layout, View};
use cad_kernel::Kernel;
use serde_json::{json, Value};

/// Executable names of the OrcaSlicer CLI on PATH.
const CLI_NAMES: [&str; 2] = ["orca-slicer", "OrcaSlicer"];

/// The error when no slicer is found.
const NO_SLICER: &str = "no slicer found. `cad slice` supports OrcaSlicer (more slicers are \
     planned). Install it: macOS `brew install --cask orcaslicer`; Linux and Windows \
     https://github.com/OrcaSlicer/OrcaSlicer/releases. cadai looks for `orca-slicer` or \
     `OrcaSlicer` on PATH and for /Applications/OrcaSlicer.app. Hint: set CADAI_SLICER to the \
     slicer executable if it is somewhere else.";

/// File names inside the work directory.
const LOG: &str = "slicer.log";
const STDOUT: &str = "slicer.stdout";
const OUT_DIR: &str = "out";
const JOB_3MF: &str = "out.gcode.3mf";
const PLATE_GCODE: &str = "plate_1.gcode";
const PLATE_STATS: &str = "plate_1.statistics.json";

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
}

/// The kind of the slicer `exe`: from its file name, else from its `--help` output.
pub fn kind_of(exe: &Path) -> Result<Kind, String> {
    let _ = exe;
    todo!()
}

/// The first installed slicer of `kind`: on `path_var`, else in `locations`.
pub fn find_slicer_of(
    kind: Kind,
    path_var: Option<&OsStr>,
    locations: &[PathBuf],
) -> Option<Slicer> {
    let _ = (kind, path_var, locations);
    todo!()
}

/// The system preset `name` of `ty` (`machine`, `process`, `filament`) from the Bambu Studio
/// presets in `profiles`, with its `inherits` chain merged in.
pub fn bambu_preset(profiles: &Path, ty: &str, name: &str) -> Result<Value, String> {
    let _ = (profiles, ty, name);
    todo!()
}

/// Statistics and slicer version from the header of a Bambu Studio G-code file.
pub fn parse_bambu_gcode(text: &str) -> Result<(Stats, Option<String>), String> {
    let _ = text;
    todo!()
}

/// Statistics and slicer version from a PrusaSlicer G-code file (text or binary).
pub fn parse_prusa_gcode(bytes: &[u8]) -> Result<(Stats, Option<String>), String> {
    let _ = bytes;
    todo!()
}

/// Warnings and errors from the PrusaSlicer console output.
pub fn parse_prusa_output(text: &str) -> Log {
    let _ = text;
    todo!()
}

/// An installed slicer CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slicer {
    /// The executable.
    pub exe: PathBuf,
    /// Which slicer it is.
    pub kind: Kind,
    /// The directory with the slicer's packed system presets (`<Vendor>.opc`), if found
    /// next to the executable.
    pub profiles: Option<PathBuf>,
}

impl Slicer {
    /// The slicer at `exe`, with the system presets of its install if they are found.
    fn at(exe: PathBuf) -> Slicer {
        let real = std::fs::canonicalize(&exe).unwrap_or_else(|_| exe.clone());
        let profiles = real.parent().and_then(|bin| {
            [
                bin.join("../Resources/profiles"),
                bin.join("resources/profiles"),
                bin.join("../resources/profiles"),
                bin.join("../share/OrcaSlicer/resources/profiles"),
            ]
            .into_iter()
            .find(|d| bundles(d).is_some_and(|b| !b.is_empty()))
            .map(|d| std::fs::canonicalize(&d).unwrap_or(d))
        });
        Slicer {
            exe,
            kind: Kind::Orca,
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

/// Places where an OrcaSlicer install puts its CLI when it is not on PATH.
pub fn default_locations() -> Vec<PathBuf> {
    let app = "Applications/OrcaSlicer.app/Contents/MacOS/OrcaSlicer";
    let mut l = vec![Path::new("/").join(app)];
    if let Some(home) = std::env::var_os("HOME") {
        l.push(Path::new(&home).join(app));
    }
    l
}

/// Finds the slicer: `override_exe` (the value of `CADAI_SLICER`) if given, else the first
/// `orca-slicer` or `OrcaSlicer` in `path_var` (a PATH value), else the first existing
/// file of `locations`.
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
        return Ok(Slicer::at(exe));
    }
    let on_path = path_var
        .into_iter()
        .flat_map(std::env::split_paths)
        .filter(|d| !d.as_os_str().is_empty())
        .flat_map(|d| CLI_NAMES.map(|n| d.join(n)));
    on_path
        .chain(locations.iter().cloned())
        .find(|p| p.is_file())
        .map(Slicer::at)
        .ok_or_else(|| NO_SLICER.to_string())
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
        } else {
            Err(format!(
                "cannot slice to `{}`: the output name must end in .gcode.3mf (print job \
                 with the G-code inside) or .gcode (plain G-code)",
                path.display()
            ))
        }
    }
}

/// The file to pass for preset `value` of `ty` (`machine`, `process`, `filament`): an
/// existing file as given (made absolute), else a new file `file` that names the system
/// preset `value`. `option` names the command-line option in errors.
fn preset_file(value: &str, ty: &str, file: PathBuf, option: &str) -> Result<PathBuf, String> {
    let given = Path::new(value);
    if given.is_file() {
        return std::path::absolute(given)
            .map_err(|e| format!("{option}: cannot resolve the path `{value}`: {e}"));
    }
    if value.to_ascii_lowercase().ends_with(".json") {
        return Err(format!(
            "{option}: the profile file `{value}` does not exist. Hint: give an existing \
             profile JSON file, or the exact name of a system preset of the slicer."
        ));
    }
    let preset = json!({"type": ty, "name": value, "from": "system", "inherits": ""});
    std::fs::write(&file, format!("{preset}\n"))
        .map_err(|e| format!("cannot write `{}`: {e}", file.display()))?;
    Ok(file)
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

/// Prepares the slicer run in the directory `work` (absolute) for the 3MF `input`: writes
/// one preset file per preset name, links the system presets into `work/data/system`, and
/// returns the slicer arguments. The slicer writes its files into `work/out` and its log to
/// `work/slicer.log`.
pub fn prepare(
    slicer: &Slicer,
    presets: &Presets,
    work: &Path,
    input: &Path,
    output: Output,
) -> Result<Vec<OsString>, String> {
    if slicer.kind != Kind::Orca {
        todo!()
    }
    let io = |p: &Path, e: std::io::Error| format!("cannot prepare `{}`: {e}", p.display());
    let mut settings = vec![preset_file(
        &presets.printer,
        "machine",
        work.join("printer.json"),
        "--printer",
    )?];
    if let Some(process) = &presets.process {
        settings.push(preset_file(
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
            preset_file(
                f,
                "filament",
                work.join(format!("filament_{}.json", i + 1)),
                "--filament",
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let out_dir = work.join(OUT_DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io(&out_dir, e))?;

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
        std::fs::create_dir_all(&system).map_err(|e| io(&system, e))?;
        for b in bundles(profiles).unwrap_or_default() {
            let to = system.join(b.file_name().unwrap_or_default());
            link(&b, &to).map_err(|e| io(&to, e))?;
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

/// Reads the slicer's `plate_<N>.statistics.json`.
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

/// Reads the slicer log (`--debug 2 --logfile`).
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
    for line in text.lines().map(str::trim) {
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
        } else if !line.is_empty() {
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
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("cadai-slice-{}-{nanos}", std::process::id()));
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
    let input = work.join("part.3mf");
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
    let log = parse_log(&std::fs::read_to_string(work.join(LOG)).unwrap_or_default());
    if !status.success() {
        let mut msg = format!("the slicer `{}` failed ({status}).", slicer.name());
        if log.errors.is_empty() {
            let text = std::fs::read_to_string(&stdout_path).unwrap_or_default();
            let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
            for l in &lines[lines.len().saturating_sub(20)..] {
                msg.push_str(&format!("\nslicer: {l}"));
            }
        }
        for e in &log.errors {
            msg.push_str(&format!("\nslicer error: {e}"));
        }
        msg.push_str(&format!(
            "\nHint: check the presets ({}). The slicer ignores a name that is not one of \
             its system presets (exact name, as in its preset lists) and then fails on its \
             built-in settings.",
            preset_list(presets)
        ));
        for (option, file, parent) in inheriting_files(presets) {
            msg.push_str(&format!(
                "\nHint: the profile file `{file}` inherits the system preset `{parent}`; \
                 the slicer CLI cannot load a profile that inherits. Pass `{option} \
                 \"{parent}\"`, or a full profile without `inherits`."
            ));
        }
        return Err(msg);
    }
    let stats_path = work.join(OUT_DIR).join(PLATE_STATS);
    let stats = std::fs::read_to_string(&stats_path).map_err(|e| {
        format!(
            "the slicer finished but wrote no statistics (`{PLATE_STATS}`): {e}. Hint: \
             `cad slice` needs an OrcaSlicer with --export-statistics (2.5 or newer)."
        )
    })?;
    let stats = parse_statistics(&stats)?;
    let produced = work.join(OUT_DIR).join(match output {
        Output::GcodeThreeMf => JOB_3MF,
        Output::Gcode | Output::Bgcode => PLATE_GCODE,
    });
    std::fs::copy(&produced, out).map_err(|e| {
        format!(
            "cannot write `{}` from the slicer output `{}`: {e}",
            out.display(),
            produced.display()
        )
    })?;
    Ok(report(&stats, &log, presets, out))
}
