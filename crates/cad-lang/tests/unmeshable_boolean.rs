//! T275 acceptance checks: a boolean result with a face that cannot be triangulated is
//! retried with the boolean retry ladder, or refused with an error that names the face; it is
//! never reported valid.
//!
//! Reproducers `A` and `B` (ModelMania 2013 P1, bench run 2026-12-26-0827): the arm outline's
//! R20 arc follows the boss circle, but with endpoints rounded to 6 decimals the two are
//! coaxial only to ~5e-7. The plain General Fuse result has overlapping edges on the R20
//! cylinder at z = 12, and the arm's top plane cannot be triangulated.
//!
//! Provenance of expected values:
//! - `A_VOLUME`, `POCKET_VOLUME`: analytic, `python3 tests/oracle/unmeshable_boolean_a_volume.py`
//!   (12 · area(P ∪ D) + 8 · area(D) for A; 12 · area(P) − 6 · area(D ∩ P) for the pocket).
//!   build123d builds A from scratch with three-point arcs: 61073.88392697063 (2e-9 apart).
//! - `B_VOLUME`: build123d, `cd oracle && CASE=B uv run measure.py \
//!   ../crates/cad-lang/tests/oracle/unmeshable_boolean.py`.
//! - Box guards: analytic box volumes.
//! - Faces that `GUARD_A + GUARD_B` (a box centered on top of a bigger box) makes or changes:
//!   only the top face of the lower box, which gains a hole; every face of the upper box but
//!   its bottom stays, and its bottom is gone.

use std::collections::HashMap;

use cad_kernel::step_check::step_roundtrip;
use cad_kernel::testing::{boolean_runs, boolean_triangulations, inject_unmeshable_boolean};
use cad_kernel::{BooleanOp, BooleanRetry, Kernel, Mesh, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

const K: OcctKernel = OcctKernel;

const OUTLINE_A: &str = "outline = polyline([[0, 17.482353], [60.285714, 17.482353], \
    radius_arc([89.905470, 1.942232], -20), [89.905470, -30], [0, -30], [0, 17.482353]])\n";

const OUTLINE_B: &str = "outline = polyline([[2.380952, 9.712418], \
    radius_arc([60.285714, 17.482353], 80), radius_arc([89.905470, 1.942232], -20), \
    radius_arc([100.614150, -30.920982], 80), radius_arc([83.842795, -41.784462], -10), \
    radius_arc([2.065017, -9.784462], 80), radius_arc([2.380952, 9.712418], -10, large=true)])\n";

const JOIN: &str = "result = extrude(outline, 12) + cylinder(20, 20).move(70, 0, 0)\n";
const POCKET: &str = "result = extrude(outline, 12) - cylinder(20, 6).move(70, 0, 6)\n";

const A_VOLUME: f64 = 61073.88380563508;
const B_VOLUME: f64 = 47953.36411018969;
const POCKET_VOLUME: f64 = 43479.49545595491;

const GUARD: &str = "a = box(20, 20, 10)\n\
    b = box(10, 10, 10).move(5, 5, 10)\n\
    result = a + b\n";

fn a() -> String {
    format!("{OUTLINE_A}{JOIN}")
}

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&K, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn err(src: &str) -> LangError {
    match eval(&K, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// Volume of a valid one-solid result.
fn volume(m: &Model<OcctShape>) -> f64 {
    let metrics = K.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    metrics.volume
}

/// The mesh that `cad export` writes (tolerance 1e-3 of the bounding-box diagonal).
fn export_mesh(shape: &OcctShape) -> Mesh {
    let b = K.metrics(shape).unwrap().bbox;
    let diagonal = (0..3)
        .map(|i| (b.max[i] - b.min[i]).powi(2))
        .sum::<f64>()
        .sqrt();
    K.mesh(shape, 1e-3 * diagonal)
        .unwrap_or_else(|e| panic!("mesh: {e}"))
}

/// Volume inside the mesh (divergence theorem). Panics when the mesh is not closed: each
/// directed edge must have as many opposite edges.
fn closed_mesh_volume(mesh: &Mesh) -> f64 {
    let key = |i: u32| mesh.positions[i as usize].map(|c| (c + 0.0).to_bits());
    let mut edges: HashMap<([u64; 3], [u64; 3]), i64> = HashMap::new();
    let mut six_v = 0.0;
    for t in &mesh.triangles {
        for (p, q) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (p, q) = (key(p), key(q));
            if p != q {
                *edges.entry((p, q)).or_default() += 1;
                *edges.entry((q, p)).or_default() -= 1;
            }
        }
        let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
        six_v += a[0] * (b[1] * c[2] - b[2] * c[1])
            + a[1] * (b[2] * c[0] - b[0] * c[2])
            + a[2] * (b[0] * c[1] - b[1] * c[0]);
    }
    let open = edges.values().filter(|&&n| n != 0).count();
    assert_eq!(open, 0, "the mesh has {open} open directed edges");
    six_v / 6.0
}

/// One valid solid with volume `want` (1e-6 relative), a closed export mesh, an STL file and
/// a STEP round-trip.
fn exports_and_matches(name: &str, src: &str, want: f64) -> Model<OcctShape> {
    let m = ok(src);
    let shape = m.result();
    let got = volume(&m);
    assert!(
        (got - want).abs() <= 1e-6 * want,
        "{name}: volume {got}, expected {want}"
    );
    let mesh = export_mesh(shape);
    let meshed = closed_mesh_volume(&mesh);
    assert!(
        (meshed - got).abs() <= 2e-3 * got,
        "{name}: mesh volume {meshed}, solid volume {got}"
    );
    let dir = std::env::temp_dir().join(format!("cadai-t275-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    cad_kernel::export::write_stl(&mesh, &dir.join("part.stl")).unwrap();
    let step = dir.join("part.step");
    K.export_step(shape, &step).unwrap();
    step_roundtrip(&K, shape, &step).unwrap_or_else(|e| panic!("{name}: {e}"));
    std::fs::remove_dir_all(&dir).unwrap();
    m
}

/// The retry warnings of `m` whose reason is a face that could not be triangulated.
fn mesh_retry_warnings(m: &Model<OcctShape>) -> Vec<&LangError> {
    m.warnings
        .iter()
        .filter(|w| {
            w.message.contains("needed a retry") && w.message.contains("could not be triangulated")
        })
        .collect()
}

#[test]
fn a_is_one_valid_solid_that_exports() {
    exports_and_matches("a", &a(), A_VOLUME);
}

#[test]
fn b_is_one_valid_solid_that_exports() {
    exports_and_matches("b", &format!("{OUTLINE_B}{JOIN}"), B_VOLUME);
}

#[test]
fn a_shows_the_retry_warning_with_the_triangulation_reason() {
    let m = ok(&a());
    let found = mesh_retry_warnings(&m);
    assert_eq!(found.len(), 1, "warnings: {:?}", m.warnings);
    let w = found[0];
    assert_eq!(w.line, 2, "{w}");
    assert!(w.message.contains("`result`"), "{w}");
    assert!(w.message.contains("face at ("), "names the face: {w}");
    assert!(!w.hint.trim().is_empty(), "warning without a hint: {w}");
}

/// The kernel's plain union of A's operands refuses the solid and names the face; one
/// triangulation run for that one result.
#[test]
fn the_kernel_refuses_the_plain_union_of_a() {
    let arm = ok(&format!("{OUTLINE_A}result = extrude(outline, 12)\n"));
    let boss = ok("result = cylinder(20, 20).move(70, 0, 0)\n");
    let (runs, _) = boolean_triangulations();
    let Err(e) = K.union(arm.result(), boss.result()) else {
        panic!("the plain union returned the bad solid");
    };
    assert_eq!(boolean_triangulations().0 - runs, 1);
    assert!(e.is_unmeshable(), "{e}");
    assert!(e.message.contains("cannot be triangulated"), "{e}");
    assert!(e.message.contains("face at ("), "{e}");
    // A fuzzy run of the same operands gives faces that all triangulate.
    let fixed = K
        .boolean_retry(
            BooleanOp::Union,
            arm.result(),
            boss.result(),
            BooleanRetry::Fuzzy(1e-5),
        )
        .unwrap_or_else(|e| panic!("fuzzy union: {e}"));
    closed_mesh_volume(&export_mesh(&fixed));
}

/// The natural case of `-`: a pocket of the boss circle into the arm.
#[test]
fn a_pocket_on_the_near_coaxial_arc_is_retried_too() {
    let m = exports_and_matches("pocket", &format!("{OUTLINE_A}{POCKET}"), POCKET_VOLUME);
    assert_eq!(
        mesh_retry_warnings(&m).len(),
        1,
        "warnings: {:?}",
        m.warnings
    );
}

/// The point after `face at (` in `text`.
fn face_point(text: &str) -> [f64; 3] {
    let (_, rest) = text
        .split_once("face at (")
        .unwrap_or_else(|| panic!("no face position in: {text}"));
    let (inner, _) = rest.split_once(')').unwrap();
    let v: Vec<f64> = inner.split(", ").map(|n| n.parse().unwrap()).collect();
    [v[0], v[1], v[2]]
}

/// The hook marks a changed face of every result: no retry cures it.
#[test]
fn a_boolean_that_no_retry_cures_is_an_error_that_names_the_face() {
    inject_unmeshable_boolean(1000);
    let e = err(GUARD);
    inject_unmeshable_boolean(0);
    let text = e.to_string();
    assert_eq!(e.line, 3, "{text}");
    // The operator, counted with `awk '{print index($0, "+")}'`.
    assert_eq!(e.col, 12, "{text}");
    assert!(text.contains("cannot be triangulated"), "{text}");
    assert!(text.contains("plane face at ("), "{text}");
    // The only face the union changed: the top of the lower box, z = 10.
    let p = face_point(&text);
    assert!((p[2] - 10.0).abs() < 1e-9, "{p:?}: {text}");
    assert!(!e.hint.trim().is_empty(), "no hint: {text}");
}

/// The hook marks only the plain result: the first retry passes, with the warning, and the
/// result is the exact one.
#[test]
fn a_hooked_union_difference_and_intersection_retry_with_the_reason() {
    for (src, want) in [
        (GUARD, 5000.0),
        (
            "result = box(20, 20, 10) - box(10, 10, 20).move(5, 5, -5)\n",
            3000.0,
        ),
        (
            "result = box(20, 20, 10) & box(10, 10, 10).move(5, 5, 5)\n",
            500.0,
        ),
    ] {
        inject_unmeshable_boolean(1);
        let m = ok(src);
        inject_unmeshable_boolean(0);
        assert_eq!(
            mesh_retry_warnings(&m).len(),
            1,
            "{src}: warnings: {:?}",
            m.warnings
        );
        let got = volume(&m);
        assert!(
            (got - want).abs() <= 1e-9 * want,
            "{src}: {got}, expected {want}"
        );
    }
}

#[test]
fn a_good_boolean_keeps_its_result_and_has_no_warning() {
    let (runs, _) = boolean_triangulations();
    let fuse_runs = boolean_runs();
    let m = ok(GUARD);
    assert!(m.warnings.is_empty(), "warnings: {:?}", m.warnings);
    let got = volume(&m);
    assert!((got - 5000.0).abs() <= 1e-9 * 5000.0, "{got}");
    // At most one triangulation run per boolean result.
    let runs = boolean_triangulations().0 - runs;
    assert!(runs >= 1, "the union was not checked");
    assert!(runs <= boolean_runs() - fuse_runs, "{runs} runs");
}

/// The kernel's union of the guard boxes: one run, on the one face it changed.
#[test]
fn the_check_triangulates_only_the_faces_the_boolean_made_or_changed() {
    let a = ok("result = box(20, 20, 10)\n");
    let b = ok("result = box(10, 10, 10).move(5, 5, 10)\n");
    let (runs, faces) = boolean_triangulations();
    let u = K.union(a.result(), b.result()).unwrap();
    let (runs2, faces2) = boolean_triangulations();
    assert_eq!(runs2 - runs, 1);
    assert_eq!(faces2 - faces, 1);
    assert!((K.volume(&u).unwrap() - 5000.0).abs() < 1e-9 * 5000.0);
}

/// Review check: faces that the face merge made count as changed. `box(20, 20, 10)` joined
/// with `box(10, 10, 10)` at x = 20 merges the two tops, the two bottoms and the two fronts
/// (y = 0) into one face each, and leaves the first box's face at x = 20 with a part cut
/// away: at least these 4 faces are triangulated. The face merge may rebuild a neighbour of a
/// merged face without changing its geometry, and its history then counts that face as
/// changed; so only the bound is fixed: fewer than all 8 faces (the first box's face at
/// y = 20 touches no new or merged face). Volume: 4000 + 1000.
#[test]
fn the_check_triangulates_the_faces_the_merge_made() {
    let a = ok("result = box(20, 20, 10)\n");
    let b = ok("result = box(10, 10, 10).move(20, 0, 0)\n");
    let (runs, faces) = boolean_triangulations();
    let u = K.union(a.result(), b.result()).unwrap();
    let (runs2, faces2) = boolean_triangulations();
    assert_eq!(runs2 - runs, 1);
    assert_eq!(K.faces(&u).unwrap().len(), 8);
    assert!(
        (4..8).contains(&(faces2 - faces)),
        "{} faces",
        faces2 - faces
    );
    assert!((K.volume(&u).unwrap() - 5000.0).abs() < 1e-9 * 5000.0);
}
