//! T122 acceptance checks: a fillet whose only fault is one mis-parametrised edge curve
//! gives a sound solid.
//!
//! Reproducer (found in ModelMania 2003 Phase 1): an arc band 10 wide merged with a boss
//! r20, 10 high; fillet of every top rim edge. The outer band arc is internally tangent to
//! the boss, the inner arc meets the boss circle at a reflex corner. OCCT returns a solid
//! that `BRepCheck_Analyzer` accepts, but one new edge on the top face has a tolerance of
//! about 43 (r = 1) or 50 (r = 3).
//!
//! Volume provenance: `tests/oracle/fillet_band_boss.py` (Green's theorem on the plan
//! offset inward by d(z) = r − sqrt(r² − (z − 10 + r)²), corners mitred, Gauss-Legendre
//! 16 and 32 points agree within 1e-12; the plan area matches build123d within 1e-14):
//! - r = 1: 20248.6470193551
//! - r = 3: 19783.4937886429

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const BODY: &str = "xc = -35.5\n\
    R = (xc * xc + 47 * 47 - 400) / (94 - 40)\n\
    zc = -47 + R\n\
    t = atan2(-xc, zc)\n\
    band = polyline([[-60, -47], [xc, -47], arc([xc + R * sin(t / 2), zc - R * cos(t / 2)], [xc + R * sin(t), zc - R * cos(t)]), [xc + (R - 10) * sin(t), zc - (R - 10) * cos(t)], arc([xc + (R - 10) * sin(t / 2), zc - (R - 10) * cos(t / 2)], [xc, -37]), [-60, -37], [-60, -47]])\n\
    body = extrude(band, 10) + cylinder(20, 10)\n";

fn check_rim_fillet(radius: f64, expected: f64) {
    let src = format!("{BODY}result = body.edges(\">Z\").fillet({radius})\n");
    let model = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("expected success: {e}"));
    let shape = model.result();
    assert!(OcctKernel.is_valid(shape).expect("validity"), "valid");
    let tolerance = OcctKernel.max_tolerance(shape).expect("tolerance");
    assert!(
        tolerance <= 1e-3,
        "largest edge/vertex tolerance {tolerance} > 1e-3"
    );
    let volume = OcctKernel.metrics(shape).expect("metrics").volume;
    let rel = (volume - expected).abs() / expected;
    assert!(rel <= 1e-6, "volume {volume} vs oracle {expected}: {rel:e}");

    // The STEP copy keeps the 3D curves and rebuilds the face boundaries: a solid whose
    // faces close up keeps its volume.
    let path = std::env::temp_dir().join(format!("t122-r{radius}-{}.step", std::process::id()));
    OcctKernel.export_step(shape, &path).expect("export");
    let back = OcctKernel.import_step(&path).expect("import");
    let _ = std::fs::remove_file(&path);
    let step = OcctKernel.metrics(&back).expect("metrics").volume;
    let rel = (step - expected).abs() / expected;
    assert!(
        rel <= 1e-6,
        "STEP volume {step} vs oracle {expected}: {rel:e}"
    );
}

#[test]
fn rim_fillet_r1_gives_a_tight_solid() {
    check_rim_fillet(1.0, 20248.6470193551);
}

#[test]
fn rim_fillet_r3_gives_a_tight_solid() {
    check_rim_fillet(3.0, 19783.4937886429);
}
