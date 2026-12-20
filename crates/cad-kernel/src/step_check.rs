//! STEP round-trip check: re-read an exported STEP file and compare it with the shape that
//! was written (validity, solid count, volume, bounding box).

use std::path::Path;

use crate::{Kernel, KernelError};

/// Relative volume tolerance of the round trip.
pub const VOLUME_REL_TOL: f64 = 1e-6;

/// Bounding-box tolerance of the round trip, relative to the largest box side (at least
/// this many mm for a tiny part).
pub const BBOX_REL_TOL: f64 = 1e-6;

/// Re-reads the STEP file at `path` and compares it with `shape`. A difference is an error
/// that names each metric that differs, with both values.
pub fn step_roundtrip<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    path: &Path,
) -> Result<(), KernelError> {
    let _ = (kernel, shape, path);
    todo!()
}
