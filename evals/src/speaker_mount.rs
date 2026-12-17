//! Checker of the `speaker-wall-mount` benchmark task: measures the six STL outputs and
//! compares them with the task's `reference.json`. Reads only STL files and the reference,
//! never cadai internals.

use std::path::Path;

use serde_json::Value;

/// Benchmark task name.
pub const TASK: &str = "speaker-wall-mount";

/// Geometry of one STL mesh.
#[derive(Debug, Clone)]
pub struct MeshMeasurement {
    /// Closed, consistently wound, one connected component, positive volume.
    pub valid: bool,
    /// Why the mesh is not a valid closed solid.
    pub problems: Vec<String>,
    /// mm³.
    pub volume: f64,
    pub bbox_min: [f64; 3],
    pub bbox_max: [f64; 3],
    /// Centre x of the footprint (vertices at the minimum z).
    pub footprint_x: f64,
    /// Unit outward normal of the largest tilted plane, if any.
    pub top_normal: Option<[f64; 3]>,
    /// `top_normal · p` for points p on that plane.
    pub top_offset: Option<f64>,
}

/// Measures an STL file (binary or ASCII).
pub fn measure_stl(_path: &Path) -> Result<MeshMeasurement, String> {
    todo!()
}

/// Score of the whole task: all six outputs.
#[derive(Debug, Clone)]
pub struct MountScore {
    /// Every output is a valid closed solid.
    pub valid: bool,
    /// Every output volume matches its variant.
    pub volume: bool,
    /// Shell and full bounding boxes match (peg-centred, B mirrored).
    pub bbox: bool,
    /// pz, normal and face angle match for every output.
    pub orientation: bool,
    /// Per-output measurements and errors.
    pub outputs: Vec<Value>,
}

/// Checks the outputs named in `reference` inside `dir`. `Err` only for an unusable reference.
pub fn check(_reference: &Path, _dir: &Path) -> Result<MountScore, String> {
    todo!()
}
