//! T255 acceptance checks: the reported bounding box is tight on a part whose trimmed spline
//! fillet faces lie on surfaces that overhang the faces (rounds next to drafted walls).
//!
//! Reproducer: ModelMania 2024 phase 2, reduced (bench run 2026-12-24-0132). Before T255 it
//! reported `y -1.1429..31.1429` for a part 30 wide.
//!
//! Provenance (analytic, no value from cadai):
//! - y within [0, 30]: the drawn footprint is y 0..30 (`rect(60, 30)` and an R15 circle at
//!   y 15). The 5° draft about the neutral plane z = 0 tilts the plate walls inward below it,
//!   the boss cone narrows upward inside its R15 base circle, and the rounds stay between
//!   their support faces.
//! - min y ≤ 3·tan 5° = 0.26247 and max y ≥ 30 − 0.26247: the drafted plate wall at x = 30,
//!   z = −3 is a point of the part. It lies below the R2 top round (setback 2 / tan 42.5° =
//!   2.18 along the wall) and above the unselected bottom edges (z = −5).
//! - z −5..20: the plate bottom (z = −5) and the boss top (z = 20) are planes.

use cad_kernel::step_check::step_roundtrip;
use cad_kernel::testing::{bbox_evaluations, integration_rules};
use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const REPRODUCER: &str = "\
plate = extrude(rect(60, 30, at=[30, 15]) + circle(15, at=[60, 15]), 5).move(0, 0, -5)
lower = plate.faces(\"#Z\").draft(5, plane(origin=[0, 0, 0], normal=[0, 0, -1]))
boss = cone(15, 15 - 20 * tan(5), 20).move(60, 15, 0)
body = lower + boss
result = body.fillet(body.edges(min_z=-4.9, max_z=19.9), 2)
";

/// 3·tan 5°: the inward offset of the drafted wall 3 below the neutral plane.
fn wall_offset() -> f64 {
    3.0 * 5.0_f64.to_radians().tan()
}

fn bbox() -> cad_kernel::BBox {
    let model = eval(&OcctKernel, REPRODUCER).unwrap_or_else(|e| panic!("{e}"));
    OcctKernel.metrics(model.result()).expect("metrics").bbox
}

#[test]
fn y_range_stays_within_the_footprint() {
    let b = bbox();
    assert!(
        b.min[1] >= -1e-3 && b.max[1] <= 30.0 + 1e-3,
        "bbox y {}..{} leaves the footprint y 0..30",
        b.min[1],
        b.max[1]
    );
}

#[test]
fn y_range_reaches_the_drafted_wall() {
    let b = bbox();
    let w = wall_offset();
    assert!(
        b.min[1] <= 0.2625 && b.max[1] >= 30.0 - 0.2625,
        "bbox y {}..{} misses the wall points at y {w} and {}",
        b.min[1],
        b.max[1],
        30.0 - w
    );
}

#[test]
fn z_range_is_exact() {
    let b = bbox();
    assert!(
        (b.min[2] + 5.0).abs() <= 1e-6 && (b.max[2] - 20.0).abs() <= 1e-6,
        "bbox z {}..{}, want -5..20",
        b.min[2],
        b.max[2]
    );
}

#[test]
fn step_roundtrip_compares_the_tight_box() {
    let model = eval(&OcctKernel, REPRODUCER).unwrap_or_else(|e| panic!("{e}"));
    let shape = model.result();
    let want = OcctKernel.metrics(shape).expect("metrics").bbox;
    assert!(
        want.min[1] >= -1e-3 && want.max[1] <= 30.0 + 1e-3,
        "exported box y {}..{} is not tight",
        want.min[1],
        want.max[1]
    );
    let path = std::env::temp_dir().join(format!("t255-{}.step", std::process::id()));
    OcctKernel.export_step(shape, &path).expect("export");
    let checked = step_roundtrip(&OcctKernel, shape, &path);
    let back = OcctKernel.import_step(&path).expect("import");
    let _ = std::fs::remove_file(&path);
    checked.unwrap_or_else(|e| panic!("round-trip check fails: {e}"));
    let got = OcctKernel
        .metrics(&back)
        .expect("metrics of the re-read file")
        .bbox;
    assert!(
        got.min[1] >= -1e-3 && got.max[1] <= 30.0 + 1e-3,
        "re-read box y {}..{} is not tight",
        got.min[1],
        got.max[1]
    );
}

/// The metrics call does at most twice its integration work: the box's extra surface points
/// and classifications are at most the 15 surface points of each Gauss-Kronrod rule.
#[test]
fn tight_box_costs_at_most_the_integration() {
    let model = eval(&OcctKernel, REPRODUCER).unwrap_or_else(|e| panic!("{e}"));
    // A fresh shape: the evaluated one may hold its metrics already.
    let fresh = OcctKernel
        .translate(model.result(), [0.0, 0.0, 0.0])
        .expect("copy");
    let rules0 = integration_rules();
    let evals0 = bbox_evaluations();
    OcctKernel.metrics(&fresh).expect("metrics");
    let rules = integration_rules() - rules0;
    let evals = bbox_evaluations() - evals0;
    assert!(rules > 0, "the metrics call integrates");
    assert!(
        evals <= 15 * rules,
        "the box used {evals} evaluations, the integration {} surface points",
        15 * rules
    );
}
