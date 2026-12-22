//! T203 acceptance checks: a union whose new edges get a large tolerance (a sphere cap fused
//! onto an extruded outline with a spline fillet face) reports its true volume and area, and
//! its STEP export passes the round-trip check.
//!
//! Reproducer: the first lines of the cadai source of ModelMania 2003 Phase 1 (bench run
//! 2026-12-22-0847). The union edge of the sphere and the R42.3 cylinder gets tolerance 0.17.
//!
//! Provenance (OCCT 8.0.1, oracle venv):
//! - Reproducer: `tests/oracle/sphere_cap_union.py`, the build123d union of cadai's STEP
//!   exports of `smoothed` (160930.70607356078) and `cap` (89797.190015114), each of which
//!   passes the round-trip check. `oracle/measure.py` (Gauss-Kronrod): volume
//!   193596.05976386683, area 28877.04758630054. Cross-check: `BRepGProp` with eps 1e-9 on
//!   cadai's STEP of the union (written with `--no-step-check`): volume 193596.1139809441,
//!   area 28877.056947136043 (3e-7 relative from the oracle).
//! - Full 2003 Phase 1 source: `oracle/measure.py` on cadai's STEP export (written with
//!   `--no-step-check`): volume 139252.79991886453. Cross-check: `BRepGProp` with eps 1e-9
//!   on the same file: 139252.80022371231.

use cad_kernel::step_check::{step_roundtrip, BBOX_REL_TOL, VOLUME_REL_TOL};
use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const HEAD: &str = "cx = 110\n\
    outline1 = polyline([[0,0],[50,0],[50,3],[79.303346146,3],radius_arc([113.834224029,20.840117865],42.338602923),[126.31177011,38.427353117],radius_arc([129.912730737,51.866321135],20),[127.90047648,73.336086686],radius_arc([106.165775971,79.159882135],12),[93.68822989,61.572646883],radius_arc([90.087269263,48.133678865],20),[92.09952352,26.663913314],radius_arc([96.855227439,18.177662179],12),radius_arc([79.303346146,13],-32.338602923),[0,13],[0,0]],plane=XZ)\n\
    base = extrude(outline1,50)\n\
    cap = sphere(35).move(cx,0,50) & box(80,50,90).move(cx-40,-50,0)\n\
    smoothed = base.edges(\"|Y\",min_x=96,max_x=97).fillet(3)\n";

const FULL_TAIL: &str = "body = smoothed + cap\n\
    web = rib(body, [[0,20],radius_arc([20,40],-20),[101,40]],10,plane=XZ.offset(5),direction=[0,-1])\n\
    rounds = (web.edges(radius=33.54102) + web.edges(\"|X\",min_y=-10.01,max_y=-9.99,max_z=14)).fillet(3)\n\
    cup = rounds - sphere(31).move(cx,0,50)\n\
    bore = cup - cylinder(12.5,60).rotate(90,X).move(cx,0,50)\n\
    bolt = (cylinder(3.3,60) + cylinder(5.5,6)).rotate(-90,X).move(cx,-50,73).rotate(15,Y,origin=[cx,0,50])\n\
    flange = bore - bolt.pattern_circular(2,axis=Y,origin=[cx,0,50])\n\
    foot = (cylinder(3.3,20) + cylinder(5.5,6).move(0,0,7)).move(15,-40,0)\n\
    result = flange - foot - foot.move(20,20,0)\n\
    expect(result, bbox=[145,50,85])\n";

const UNION_VOLUME: f64 = 193596.05976386683;
const UNION_AREA: f64 = 28877.04758630054;
const FULL_VOLUME: f64 = 139252.79991886453;

fn reproducer() -> String {
    format!("{HEAD}result = smoothed + cap\n")
}

fn full() -> String {
    format!("{HEAD}{FULL_TAIL}")
}

fn assert_close(what: &str, got: f64, want: f64) {
    let rel = (got - want).abs() / want;
    assert!(rel <= 1e-6, "{what} {got} vs oracle {want}: {rel:e}");
}

fn roundtrip(src: &str, name: &str) {
    let model = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected success: {e}"));
    let shape = model.result();
    let path = std::env::temp_dir().join(format!("t203-{name}-{}.step", std::process::id()));
    OcctKernel.export_step(shape, &path).expect("export");
    let checked = step_roundtrip(&OcctKernel, shape, &path);
    let _ = std::fs::remove_file(&path);
    checked.unwrap_or_else(|e| panic!("round-trip check fails: {e}"));
}

#[test]
fn union_volume_matches_the_oracle() {
    let model = eval(&OcctKernel, &reproducer()).unwrap_or_else(|e| panic!("{e}"));
    let shape = model.result();
    assert!(OcctKernel.is_valid(shape).expect("validity"), "valid");
    let m = OcctKernel.metrics(shape).expect("metrics");
    assert_close("volume", m.volume, UNION_VOLUME);
}

#[test]
fn union_area_matches_the_oracle() {
    let model = eval(&OcctKernel, &reproducer()).unwrap_or_else(|e| panic!("{e}"));
    let m = OcctKernel.metrics(model.result()).expect("metrics");
    assert_close("area", m.area, UNION_AREA);
}

#[test]
fn union_step_export_passes_the_round_trip() {
    assert_eq!(
        VOLUME_REL_TOL, 1e-6,
        "round-trip volume tolerance unchanged"
    );
    assert_eq!(BBOX_REL_TOL, 1e-6, "round-trip bbox tolerance unchanged");
    roundtrip(&reproducer(), "union");
}

#[test]
fn full_2003_phase1_exports_and_matches_the_oracle() {
    roundtrip(&full(), "full");
    let model = eval(&OcctKernel, &full()).unwrap_or_else(|e| panic!("{e}"));
    let m = OcctKernel.metrics(model.result()).expect("metrics");
    assert_close("volume", m.volume, FULL_VOLUME);
}
