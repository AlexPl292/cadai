//! Golden part evals: build each part in `evals/parts/<name>/` with cadai and compare its
//! metrics with `expected.json`, which the independent oracle (build123d) generates.

use std::collections::BTreeMap;
use std::path::Path;

use cad_kernel::{BBox, KernelError, Metrics, OcctKernel, OcctShape};

mod parts;

/// Builds a part with the OCCT kernel.
pub type ModelFn = fn(&OcctKernel) -> Result<OcctShape, KernelError>;

/// Registered part models: (directory name under `evals/parts/`, builder).
pub fn models() -> &'static [(&'static str, ModelFn)] {
    parts::MODELS
}

/// Reference metrics as printed by `oracle/measure.py`.
#[derive(Debug, Clone, PartialEq)]
pub struct Expected {
    pub volume: f64,
    pub area: f64,
    pub bbox: BBox,
    pub face_count: usize,
    pub edge_count: usize,
    pub vertex_count: usize,
    pub is_valid: bool,
    /// build123d `GeomType` name (`PLANE`, `CYLINDER`, ...) → face count.
    pub face_types: BTreeMap<String, usize>,
}

impl Expected {
    /// Parses the JSON that `oracle/measure.py` prints.
    pub fn from_json(_text: &str) -> Result<Expected, String> {
        todo!()
    }
}

/// Allowed deviation per metric. Counts, face types and validity must match exactly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tolerances {
    /// Relative tolerance for volume.
    pub volume_rel: f64,
    /// Relative tolerance for surface area.
    pub area_rel: f64,
    /// Absolute tolerance for each bounding-box coordinate, in model units (mm).
    pub bbox_abs: f64,
}

/// Tolerances the suite uses for every part.
pub const TOLERANCES: Tolerances = Tolerances {
    volume_rel: 1e-6,
    area_rel: 1e-6,
    bbox_abs: 1e-5,
};

/// Every metric where `got` deviates from `expected` beyond `tol`, one message each.
/// An empty list means the part matches.
pub fn compare(_got: &Metrics, _expected: &Expected, _tol: &Tolerances) -> Vec<String> {
    todo!()
}

/// Result of one part: `Ok` with its metrics, or `Err` with one message per problem.
pub type PartOutcome = Result<Metrics, Vec<String>>;

/// Report for one part: a single line when it passes; on failure a `FAIL` line followed by
/// one indented line per problem.
pub fn report_line(_name: &str, _outcome: &PartOutcome) -> String {
    todo!()
}

/// Outcome of a suite run.
#[derive(Debug, Clone, PartialEq)]
pub struct SuiteReport {
    /// (part name, outcome), sorted by name.
    pub parts: Vec<(String, PartOutcome)>,
}

impl SuiteReport {
    /// `true` if at least one part ran and every part passed.
    pub fn ok(&self) -> bool {
        todo!()
    }

    /// Compact text: one `report_line` per part and a summary line.
    pub fn render(&self) -> String {
        todo!()
    }
}

/// Runs every part directory under `root` with the matching model from `models`.
/// A directory without a model, a model without a directory, or a missing `model.rs`,
/// `oracle.py` or `expected.json` is a failed part.
pub fn run_suite(_root: &Path, _models: &[(&'static str, ModelFn)]) -> SuiteReport {
    todo!()
}
