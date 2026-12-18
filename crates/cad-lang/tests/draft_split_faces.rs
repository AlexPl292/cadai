//! T084 acceptance checks: `draft` of R30 end faces that an intersection made tangent to the
//! old end planes (ModelMania 2019 Phase 2 bracket ends).
//!
//! Provenance of the expected volume: build123d oracle of the same construction. The body is
//! `extrude(Circle(8) + Polygon(tangent points, (∓12, 22)), 35, both=True)` on `Plane.YZ`
//! (tangent points from P = (±12, 22) to the circle r 8: r²/d²·P ± r·√(d² − r²)/d²·P⊥),
//! intersected with the extruded plan (circle r30 at (±5, 0) united with a 40 × 60 rectangle,
//! the two results intersected), z −10..30. `BRepOffsetAPI_DraftAngle` tilts the two r30
//! faces by 5° about the plane z = 22, pull (0, 0, −1). Volume by `oracle/measure.py`
//! (Gauss-Kronrod): 36190.66673741573; build123d `.volume` gives 36190.66639 (agrees to 1e-8).
//! The oracle result has 2 cone faces and a bbox x of ±35 (1e-7 bbox gap).

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const SRC: &str = r#"sec = hull([circle(8, plane=YZ), [-12, 22], [12, 22]])
body = extrude(move(sec, -35, 0, 0), 70)
plan = (circle(30, at=[5, 0]) + rect(40, 60, center=true).move(-15, 0, 0)) & (circle(30, at=[-5, 0]) + rect(40, 60, center=true).move(15, 0, 0))
b0 = body & extrude(plan, 40).move(0, 0, -10)
dr = b0.faces(type="cylinder", radius=30).draft(5, plane(origin=[0, 0, 22], normal=[0, 0, -1]))
"#;

const ORACLE_VOLUME: f64 = 36190.66673741573;

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

#[test]
fn draft_of_r30_ends_split_by_intersection() {
    let m = metrics(SRC);
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert!(
        (m.volume - ORACLE_VOLUME).abs() <= 1e-6 * ORACLE_VOLUME,
        "got {}, expected {ORACLE_VOLUME}",
        m.volume
    );
    assert!((m.bbox.min[0] + 35.0).abs() <= 1e-6, "bbox {:?}", m.bbox);
    assert!((m.bbox.max[0] - 35.0).abs() <= 1e-6, "bbox {:?}", m.bbox);
}

#[test]
fn draft_of_r30_ends_gives_one_cone_per_end() {
    let m = metrics(SRC);
    assert_eq!(m.face_types.cone, 2, "{:?}", m.face_types);
    assert_eq!(
        m.face_types.cylinder, 1,
        "only the r8 bottom: {:?}",
        m.face_types
    );
}
