//! T300 acceptance checks: a boolean on a part with a narrow flat strip (a 0.04-wide flat
//! between two rounds of a 4-wide ring wall) gives the same valid solid whether or not the
//! part went through an identity transform (`rotate(0)`, `move(0, 0, 0)`).
//!
//! Reproducer (ModelMania 2023, bench run 2026-12-29-2043, cadai session job 48524-4): the
//! 2 mm slit cut through the ring clamp. The plain cut failed the triangulation check on the
//! ring side plane, whose 0.04 strip is narrower than the export tolerance (0.12), with or
//! without the identity transform depending on the run.
//!
//! Provenance of expected values:
//! - `A_VOLUME`, `B_VOLUME`: build123d cuts the slit box from cadai's STEP export of the uncut
//!   part (`rs` of program A, `shaped` of program B, `rotate(0)` variant):
//!   `cd oracle && PART=<part.step> uv run measure.py \
//!   ../crates/cad-lang/tests/oracle/identity_transform_strip.py` (Gauss-Kronrod volume; valid,
//!   one solid, 37 and 33 faces). Cross-check (`T300_CHECK=1`): part volume minus the cut
//!   result against the volume of slit ∩ part, an independent boolean: 1108.782968 vs
//!   1108.782450 (A) and 1108.608047 vs 1108.608576 (B), 1e-8 of the result apart.
//! - The three variants of A (and the two of B) are the same solid, so they must agree with
//!   each other: one volume (1e-6 relative) and one face count.

use cad_kernel::testing::check_meshings;
use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, Model};

const K: OcctKernel = OcctKernel;

const A_VOLUME: f64 = 50552.20614886918;
const B_VOLUME: f64 = 50549.58644580124;

/// Program A with `ra = {arm}`; with `rounded` false (no 0.45 round), program B.
fn program(arm: &str, rounded: bool) -> String {
    let rs = if rounded {
        "rs = shaped.fillet(shaped.edges(radius=ro, created_by=ear), 0.45)\n"
    } else {
        "rs = shaped\n"
    };
    format!(
        "ro = 25\n\
         ri = 21\n\
         ax = -50.5\n\
         xt = -sqrt(ro * ro - 10 * 10)\n\
         side = polyline([[ax, -ro], [0, -ro], radius_arc([xt, -10], ro, large=true), \
         [ax, -10]], plane=XZ)\n\
         ringarm = extrude(side, 30, symmetric=true) + cylinder(15, 15).move(ax, 0, -ro)\n\
         bore = cylinder(ri, 40).rotate(-90, axis=X).move(0, -20, 0)\n\
         ra0 = ringarm - bore\n\
         ra1 = ra0.fillet(ra0.edges() - ra0.edges(radius=ri), 2)\n\
         ra2 = ra1.fillet(ra1.edges(radius=ri), 1.98)\n\
         ra = {arm}\n\
         ear = box(30, 25, 30).move(12.5, -12.5, -15)\n\
         shaped = ra + (ear - bore)\n\
         {rs}\
         result = rs - box(30, 40, 2).move(15, -20, -1)\n"
    )
}

const ARMS: [&str; 3] = ["ra2.rotate(0, axis=Y)", "ra2.move(0, 0, 0)", "ra2"];

fn ok(name: &str, src: &str) -> Model<OcctShape> {
    match eval(&K, src) {
        Ok(m) => m,
        Err(e) => panic!("{name}: expected a solid, got: {e}"),
    }
}

/// Volume and face count of a valid one-solid result.
fn measure(name: &str, m: &Model<OcctShape>) -> (f64, usize) {
    let metrics = K.metrics(m.result()).unwrap();
    assert!(metrics.valid, "{name}: the result fails BRepCheck");
    assert_eq!(metrics.solids, 1, "{name}");
    (metrics.volume, K.faces(m.result()).unwrap().len())
}

/// The mesh that `cad export` writes (tolerance 1e-3 of the bounding-box diagonal), as an STL.
fn exports_stl(name: &str, shape: &OcctShape) {
    let b = K.metrics(shape).unwrap().bbox;
    let diagonal = (0..3)
        .map(|i| (b.max[i] - b.min[i]).powi(2))
        .sum::<f64>()
        .sqrt();
    let mesh = K
        .mesh(shape, 1e-3 * diagonal)
        .unwrap_or_else(|e| panic!("{name}: mesh: {e}"));
    let dir = std::env::temp_dir().join(format!("cadai-t300-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    cad_kernel::export::write_stl(&mesh, &dir.join("part.stl")).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_with_rotate_zero_is_the_oracle_solid_and_exports() {
    let m = ok("A rotate(0)", &program(ARMS[0], true));
    let (got, _) = measure("A rotate(0)", &m);
    assert!(
        (got - A_VOLUME).abs() <= 1e-5 * A_VOLUME,
        "volume {got}, expected {A_VOLUME}"
    );
    exports_stl("a", m.result());
}

#[test]
fn a_gives_one_solid_with_and_without_the_identity_transform() {
    let results: Vec<(f64, usize)> = ARMS
        .iter()
        .map(|arm| {
            let m = ok(arm, &program(arm, true));
            measure(arm, &m)
        })
        .collect();
    let (v0, f0) = results[0];
    for (arm, (v, f)) in ARMS.iter().zip(&results) {
        assert!(
            (v - v0).abs() <= 1e-6 * v0,
            "`ra = {arm}`: volume {v}, `ra = {}`: {v0}",
            ARMS[0]
        );
        assert_eq!(*f, f0, "`ra = {arm}`: {f} faces, `ra = {}`: {f0}", ARMS[0]);
        assert!(
            (v - A_VOLUME).abs() <= 1e-5 * A_VOLUME,
            "`ra = {arm}`: volume {v}, expected {A_VOLUME}"
        );
    }
}

#[test]
fn b_cuts_the_slit_with_and_without_the_identity_transform() {
    for arm in [ARMS[0], ARMS[2]] {
        let m = ok(arm, &program(arm, false));
        let (got, _) = measure(arm, &m);
        assert!(
            (got - B_VOLUME).abs() <= 1e-5 * B_VOLUME,
            "`ra = {arm}`: volume {got}, expected {B_VOLUME}"
        );
    }
}

/// Review check: a boolean whose faces all mesh at the export tolerance runs one BRepMesh
/// run in its face check; the finer deflections run only for a face that fails (program A
/// without the transform, whose strip face fails at the export tolerance).
#[test]
fn finer_meshes_run_only_for_a_face_that_fails() {
    let a = ok("a", "result = box(20, 20, 10)\n");
    let b = ok("b", "result = box(10, 10, 10).move(5, 5, 10)\n");
    let before = check_meshings();
    K.union(a.result(), b.result()).unwrap();
    assert_eq!(check_meshings() - before, 1);
    let src = program(ARMS[2], true).replace("result = rs - box", "slit = box");
    let rs = ok("rs", &format!("{src}result = rs\n"));
    let slit = ok("slit", "result = box(30, 40, 2).move(15, -20, -1)\n");
    let before = check_meshings();
    K.difference(rs.result(), slit.result()).unwrap();
    assert!(check_meshings() - before > 1, "no finer mesh ran");
}
