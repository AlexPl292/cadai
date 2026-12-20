//! `cad slice`: G-code from a part through an installed slicer CLI (OrcaSlicer), run as a
//! child process with a time limit. cadai passes only the presets the user names (system
//! presets by name, or profile files) and never adds print settings of its own.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::Duration;

use cad_kernel::Kernel;

/// An installed slicer CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slicer {
    /// The executable.
    pub exe: PathBuf,
    /// The directory with the slicer's packed system presets (`<Vendor>.opc`), if found
    /// next to the executable.
    pub profiles: Option<PathBuf>,
}

/// Places where an OrcaSlicer install puts its CLI when it is not on PATH.
pub fn default_locations() -> Vec<PathBuf> {
    todo!()
}

/// Finds the slicer: `override_exe` (the value of `CADAI_SLICER`) if given, else the first
/// `orca-slicer` or `OrcaSlicer` in `path_var` (a PATH value), else the first existing
/// file of `locations`.
pub fn find_slicer(
    override_exe: Option<&OsStr>,
    path_var: Option<&OsStr>,
    locations: &[PathBuf],
) -> Result<Slicer, String> {
    let _ = (override_exe, path_var, locations);
    todo!()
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
}

impl Output {
    /// Kind of `path` by its name (case-insensitive).
    pub fn of(path: &Path) -> Result<Output, String> {
        let _ = path;
        todo!()
    }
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
    let _ = (slicer, presets, work, input, output);
    todo!()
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
    let _ = text;
    todo!()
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
    let _ = text;
    todo!()
}

/// The observation of a finished slice.
pub fn report(stats: &Stats, log: &Log, presets: &Presets, out: &Path) -> String {
    let _ = (stats, log, presets, out);
    todo!()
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
    let _ = (kernel, shape, slicer, presets, out, limit);
    todo!()
}
