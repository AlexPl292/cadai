//! STEP round-trip check: re-read an exported STEP file and compare it with the shape that
//! was written (validity, solid count, volume, bounding box).

use std::path::Path;

use crate::coaxial::{describe, near_coaxial_in, NEAR_COAXIAL_FIX};
use crate::{BBox, Kernel, KernelError};

/// Relative volume tolerance of the round trip. On the golden parts an intact round trip
/// changes the volume by at most 1.1e-7 (`m6_bolt`: the volume integration over helical
/// spline faces); planar and analytic parts by < 1e-12.
pub const VOLUME_REL_TOL: f64 = 1e-6;

/// Bounding-box tolerance of the round trip, relative to the largest box side (1e-6 mm at
/// least, for a tiny part). On the golden parts an intact round trip changes the bbox by
/// < 1e-7 of the side.
pub const BBOX_REL_TOL: f64 = 1e-6;

const HINT: &str = "Hint: the file was written but may not open as this part in other CAD \
    tools. Try a simpler construction of the feature that changed (e.g. fewer tiny faces or \
    slivers), then export again; skip this check only for very large parts.";

/// Re-reads the STEP file at `path` and compares it with `shape`. A difference is an error
/// that names each metric that differs, with both values.
pub fn step_roundtrip<K: Kernel>(
    kernel: &K,
    shape: &K::Shape,
    path: &Path,
) -> Result<(), KernelError> {
    let op = format!("STEP round-trip check ({})", path.display());
    let fail = |message: String| KernelError {
        op: op.clone(),
        message,
    };
    // The cause of a failed round trip when the part has nearly coaxial circles, with its fix.
    let cause = || {
        let pairs = near_coaxial_in(kernel, shape);
        let p = pairs.first()?;
        Some(format!(
            "Cause: the part has {} nearly coaxial circle pair(s), the first: {} (axis near \
             ({}, {}, {})); the re-read faces on such circles do not close. {NEAR_COAXIAL_FIX}",
            pairs.len(),
            describe(p),
            num(p.at[0]),
            num(p.at[1]),
            num(p.at[2])
        ))
    };
    let want = kernel
        .metrics(shape)
        .map_err(|e| fail(format!("metrics of the exported part: {e}")))?;
    let back = kernel.import_step(path).map_err(|e| {
        let what = if e.message.contains("BRepCheck_Analyzer") {
            "the re-read shape is not valid"
        } else {
            "the STEP file cannot be read back"
        };
        let detail = e.message.trim_end_matches('.');
        fail(match cause() {
            Some(c) => format!("{what}. {c} (Re-read error: {detail}.)"),
            None => format!("{what}: {detail}. {HINT}"),
        })
    })?;
    let got = kernel
        .metrics(&back)
        .map_err(|e| fail(format!("metrics of the re-read STEP file: {e}")))?;
    let mut diffs = Vec::new();
    if !got.valid {
        diffs.push("the re-read shape is not valid".to_string());
    }
    if got.solids != want.solids {
        diffs.push(format!(
            "solids {} (re-read) vs {} (exported)",
            got.solids, want.solids
        ));
    }
    let vol_tol = VOLUME_REL_TOL * want.volume.abs().max(1.0);
    if (got.volume - want.volume).abs() > vol_tol {
        diffs.push(format!(
            "volume {} (re-read) vs {} (exported)",
            num(got.volume),
            num(want.volume)
        ));
    }
    let side = (0..3).fold(0.0_f64, |a, i| a.max(want.bbox.max[i] - want.bbox.min[i]));
    let box_tol = BBOX_REL_TOL * side.max(1.0);
    let off = (0..3).any(|i| {
        (got.bbox.min[i] - want.bbox.min[i]).abs() > box_tol
            || (got.bbox.max[i] - want.bbox.max[i]).abs() > box_tol
    });
    if off {
        diffs.push(format!(
            "bbox {} (re-read) vs {} (exported)",
            bbox(&got.bbox),
            bbox(&want.bbox)
        ));
    }
    if diffs.is_empty() {
        Ok(())
    } else {
        Err(fail(format!(
            "the re-read STEP file differs from the exported part: {}. {}",
            diffs.join("; "),
            cause().unwrap_or_else(|| HINT.to_string())
        )))
    }
}

/// `v` with at most 6 decimals, trailing zeros removed.
fn num(v: f64) -> String {
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

fn bbox(b: &BBox) -> String {
    let p = |v: [f64; 3]| format!("({}, {}, {})", num(v[0]), num(v[1]), num(v[2]));
    format!("{}..{}", p(b.min), p(b.max))
}
