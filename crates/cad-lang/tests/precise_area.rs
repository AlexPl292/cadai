//! T064 acceptance checks: `metrics.area` is precise on faces bounded by B-splines and on
//! extrusions of B-splines.
//!
//! Provenance of expected values:
//! - `SPLINE_LENGTH`: length of the emboss spline of the golden part `spline_emboss_plate`
//!   (build123d `Spline((40, 8), (50, 20), (30, 32), (10, 20), (20, 8),
//!   tangents=((1, 0), (1, 0)))`), measured in the oracle env by
//!   `GCPnts_AbscissaPoint.Length_s(BRepAdaptor_Curve(edge), 1e-12)` = 97.004597010514.
//!   The lateral emboss face is that curve extruded by 3, so its area is 3·L exactly.
//! - `EMBOSS_PLANAR`: the planar faces and the straight emboss side of that part:
//!   plate 60 × 40 × 5 = 2·2400 + 2·300 + 2·200 = 5800 (the emboss covers part of the top
//!   face, and its own top face has the same area); straight emboss side 20 × 3 = 60.
//! - `AREA_TANGENTS`: area of the T061 outline with tangents, by Green's theorem
//!   ½∮(x dy − y dx) along the spline (Simpson, 200000 steps) = 316.2288773427338
//!   (same as the eps-converged `BRepGProp.SurfaceProperties`; see `tests/spline.rs`).
//! - Analytic solids: closed-form surface areas.

use std::f64::consts::PI;

use cad_kernel::testing::{integration_rules, HANG_GUARD};
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const SPLINE_LENGTH: f64 = 97.004_597_010_514;
const EMBOSS_PLANAR: f64 = 5860.0;
const AREA_TANGENTS: f64 = 316.228_877_342_733_8;

const EMBOSS_PLATE: &str = "\
top = XY.offset(5)
plate = box(60, 40, 5)
outline = polyline([[20, 8], [40, 8], spline([[50, 20], [30, 32], [10, 20], [20, 8]], tangents=[[1, 0], [1, 0]])], plane=top)
result = plate.pad(outline, 3)
";

const WITH_TANGENTS: &str = "polyline([[0, 0], [20, 0], spline([[25, 8], [18, 16], [0, 12]], \
                             tangents=[[1, 0], [-1, 0]]), [0, 0]])";

fn metrics(src: &str) -> Metrics {
    let model = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    let m = OcctKernel.metrics(model.result()).unwrap();
    assert!(m.valid, "invalid result for {src:?}");
    m
}

fn assert_rel(got: f64, want: f64, rel: f64) {
    assert!(
        (got - want).abs() <= rel * want.abs(),
        "got {got}, expected {want} (relative error {:e}, allowed {rel:e})",
        (got - want).abs() / want.abs()
    );
}

#[test]
fn spline_emboss_plate_area_is_exact() {
    let want = EMBOSS_PLANAR + 3.0 * SPLINE_LENGTH;
    assert_rel(metrics(EMBOSS_PLATE).area, want, 1e-7);
}

#[test]
fn planar_spline_face_area_matches_greens_theorem() {
    // An extrusion by h has area 2·A + h·P (A face area, P perimeter), so
    // 2·area(h = 1) − area(h = 2) = 2·A for any perimeter.
    let a1 = metrics(&format!("result = extrude({WITH_TANGENTS}, 1)\n")).area;
    let a2 = metrics(&format!("result = extrude({WITH_TANGENTS}, 2)\n")).area;
    assert_rel((2.0 * a1 - a2) / 2.0, AREA_TANGENTS, 1e-7);
}

/// T067: plate, boss and a sloped rib with a near-full round, then fillet 2 on the rest of
/// the rib. A blend face of the second fillet made `metrics` run for minutes (area
/// integration with no work budget). The same part built in build123d is the fixture of
/// `cad-kernel/tests/area_budget.rs`, which checks the area value.
const BLEND_RIB: &str = "\
base = box(60, 30, 5)
rib = extrude(polygon([[5, 5], [56, 22], [56, 5]], plane=XZ), 4, symmetric=true).move(0, 15, 0)
b = base + rib + cylinder(10, 20).move(60, 15, 5)
rt = b.fillet(b.edges(created_by=rib, min_length=40, min_z=6), 1.999)
result = rt.fillet(rt.edges(created_by=rib) - rt.edges(created_by=rt), 2)
";

/// Gauss-Kronrod rules that eval and metrics of `BLEND_RIB` may use (T210). Measured: 21431;
/// 1624432 when a noise-only integrand has no absolute floor and spends the work budget;
/// without the budget too, it does not finish.
const BLEND_RIB_RULES: u64 = 100_000;

#[test]
fn blend_rib_metrics_finish_in_time() {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let m = metrics(BLEND_RIB);
        let _ = tx.send((m, integration_rules()));
    });
    let (m, rules) = rx
        .recv_timeout(HANG_GUARD)
        .expect("eval and metrics of the blend rib did not finish");
    assert!(
        (1..=BLEND_RIB_RULES).contains(&rules),
        "{rules} integration rules, limit {BLEND_RIB_RULES}"
    );
    // Review check. Oracle: `oracle/tests/fixtures/blend_rib.py` (the same part in
    // build123d), `BRepGProp.SurfaceProperties_s` eps 1e-10 on the in-memory part
    // (eps 1e-9 / 1e-11 agree to 8e-12 relative).
    assert_rel(m.area, 6_543.449_177_011_235, 1e-6);
}

#[test]
fn analytic_solids_keep_their_area() {
    // Guard for "analytic parts keep their values": passes before and after T064.
    // cylinder r 2, h 3: 2·π·r² + 2·π·r·h
    assert_rel(
        metrics("result = cylinder(2, 3)").area,
        8.0 * PI + 12.0 * PI,
        1e-12,
    );
    // sphere r 2: 4·π·r²
    assert_rel(metrics("result = sphere(2)").area, 16.0 * PI, 1e-12);
    // frustum r1 2, r2 1, h 3: π·r1² + π·r2² + π·(r1 + r2)·√(h² + (r1 − r2)²)
    assert_rel(
        metrics("result = cone(2, 1, 3)").area,
        4.0 * PI + PI + 3.0 * PI * 10f64.sqrt(),
        1e-12,
    );
    // box 10 × 20 × 30 with a through hole r 2 along z:
    // 2·(200 + 300 + 600) − 2·π·r² + 2·π·r·30
    assert_rel(
        metrics("result = box(10, 20, 30) - cylinder(2, 30).move(5, 10, 0)").area,
        2200.0 - 8.0 * PI + 120.0 * PI,
        1e-12,
    );
}
