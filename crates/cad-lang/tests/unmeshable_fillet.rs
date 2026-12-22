//! T211 acceptance checks: a fillet or chamfer result with a face that cannot be triangulated
//! is never reported valid. A fillet is made again at R · (1 − 1e-4), with a note; when that
//! does not cure it, and for a chamfer, the statement is an error that names the face.
//!
//! Reproducers `A` and `B` (reduced from ModelMania 2024 P2, see the issue): the R8 corner arc
//! of a drafted plate ends at x = 8, exactly 2 from the lug edge at x = 10. The round of
//! radius 2 on that edge touches the plate bottom along x = 8, so it ends in the point where
//! the corner round begins, and OCCT leaves a cylinder face of zero width there.
//!
//! Provenance of expected values:
//! - Volumes of `A` and `B`: build123d 0.14.0 at R1.9998, every face triangulated:
//!   `cd oracle && CASE=A R=1.9998 uv run measure.py \
//!   ../crates/cad-lang/tests/oracle/unmeshable_fillet.py` (and `CASE=B`).
//! - Box cases: analytic. A round of radius r on an edge of length h between two faces at a
//!   right angle removes h · r²(1 − π/4).
//! - Faces that a fillet of one vertical box edge makes or changes: the round, the two walls
//!   beside the edge, the top and the bottom: 5 of the 7 faces of the result.

use std::collections::HashMap;
use std::f64::consts::PI;

use cad_kernel::step_check::step_roundtrip;
use cad_kernel::testing::{fillet_triangulations, inject_unmeshable, long_calls};
use cad_kernel::{Kernel, Mesh, OcctKernel, OcctShape};
use cad_lang::{eval, fillet_nudges, LangError, Model};

const K: OcctKernel = OcctKernel;

const A: &str = "plate0 = extrude(fillet2d(rect(60, 30), 8), 5).move(0, 0, -5)\n\
    plate = plate0.draft(plate0.faces(\"#Z\") + plate0.faces(type=\"cylinder\"), 5, XY)\n\
    lug = extrude(rect(20, 40), 20).move(10, -5, -25)\n\
    body = plate + lug\n\
    result = body.edges(max_z=-4.5, min_z=-5.5).fillet(2)\n";

const B: &str = "plate0 = extrude(fillet2d(rect(60, 30), 8, at=[[0, 0], [0, 30]]) + \
    circle(15, at=[60, 15]), 5).move(0, 0, -5)\n\
    plate = plate0.draft(plate0.faces(\"#Z\") + plate0.faces(type=\"cylinder\"), 5, XY)\n\
    lug0 = extrude(circle(10, at=[20, -10], plane=XZ) + rect(20, 8, plane=XZ).move(10, 0, -10), \
    30, symmetric=true).move(0, 15, 0)\n\
    lug = lug0.draft(lug0.faces(\"+Y\") + lug0.faces(\"-Y\"), 5, XY)\n\
    body = plate + lug\n\
    result = body.edges(max_z=-4.5, max_x=12).fillet(2)\n";

const A_VOLUME: f64 = 24809.65505293142;
const B_VOLUME: f64 = 18979.84255472416;

/// One vertical edge of a box, the one at (20, 20).
const BOX: &str = "b = box(20, 20, 10)\n\
    result = b.edges(\"|Z\", min_x=19, min_y=19).fillet(2)\n";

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

fn rounded_as(m: &Model<OcctShape>) -> Vec<&String> {
    m.notes
        .iter()
        .filter(|n| n.contains("rounded as"))
        .collect()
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

/// Criteria 1 and 2 for a reproducer.
fn exports_and_matches(name: &str, src: &str, want: f64) {
    let m = ok(src);
    let shape = m.result();
    let mesh = export_mesh(shape);
    let got = volume(&m);
    let meshed = closed_mesh_volume(&mesh);
    assert!(
        (meshed - got).abs() <= 2e-3 * got,
        "{name}: mesh volume {meshed}, solid volume {got}"
    );
    assert!(
        (got - want).abs() <= 1e-4 * want,
        "{name}: volume {got}, expected {want}"
    );
    let dir = std::env::temp_dir().join(format!("cadai-t211-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    cad_kernel::export::write_stl(&mesh, &dir.join("part.stl")).unwrap();
    let step = dir.join("part.step");
    K.export_step(shape, &step).unwrap();
    step_roundtrip(&K, shape, &step).unwrap_or_else(|e| panic!("{name}: {e}"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_exports_and_matches_build123d() {
    exports_and_matches("a", A, A_VOLUME);
}

#[test]
fn b_exports_and_matches_build123d() {
    exports_and_matches("b", B, B_VOLUME);
}

#[test]
fn the_note_names_both_radii_and_the_reason() {
    for (src, line) in [(A, "line 5:"), (B, "line 6:")] {
        let m = ok(src);
        let notes = rounded_as(&m);
        assert_eq!(notes.len(), 1, "notes: {:?}", m.notes);
        let note = notes[0];
        assert!(note.starts_with(line), "note: {note}");
        assert!(note.contains("R2 rounded as R1.9998"), "note: {note}");
        assert!(note.contains("`result`"), "note: {note}");
        assert!(note.contains("cannot be triangulated"), "note: {note}");
        // The kernel did not fail at R2: it gave a bad face.
        assert!(!note.contains("OCCT fails"), "note: {note}");
        assert!(!note.contains('\n'), "note is not one line: {note}");
    }
}

/// The kernel call itself refuses the solid of `B` at R2 and names the face: a cylinder of
/// radius 2 beside the line x = 8.
#[test]
fn the_kernel_refuses_the_bad_solid_and_names_the_face() {
    let m = ok(&B.replace(
        "result = body.edges(max_z=-4.5, max_x=12).fillet(2)",
        "result = body",
    ));
    let body = m.result();
    let edges: Vec<usize> = K
        .edges(body)
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.bbox.max[2] <= -4.5 && e.bbox.max[0] <= 12.0)
        .map(|(i, _)| i)
        .collect();
    let Err(e) = K.fillet(body, &edges, 2.0, "r") else {
        panic!("the bad solid was returned");
    };
    assert!(e.is_unmeshable(), "{e}");
    assert!(e.message.contains("cannot be triangulated"), "{e}");
    assert!(e.message.contains("cylinder face"), "{e}");
    assert!(e.message.contains("(8, "), "{e}");
    assert!(K.fillet(body, &edges, 1.9998, "r").is_ok());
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

/// The hook marks the round of the results at both radii.
#[test]
fn a_fillet_that_the_smaller_radius_does_not_cure_is_an_error() {
    inject_unmeshable(2);
    let nudges = fillet_nudges();
    let e = err(BOX);
    assert_eq!(fillet_nudges() - nudges, 1, "one retry");
    let text = e.to_string();
    assert_eq!(e.line, 2, "{text}");
    // The method name, counted with `awk '{print index($0, "fillet")}'`.
    assert_eq!(e.col, 44, "{text}");
    assert!(text.contains("cannot be triangulated"), "{text}");
    assert!(text.contains("cylinder face at ("), "{text}");
    // The round is part of the cylinder of radius 2 about the line x = 18, y = 18.
    let p = face_point(&text);
    let r = (p[0] - 18.0).hypot(p[1] - 18.0);
    assert!((r - 2.0).abs() < 1e-3, "{p:?} is not on the round: {text}");
    assert!((0.0..=10.0).contains(&p[2]), "{p:?}: {text}");
    // What to try.
    let hint = text.split_once("Hint: ").expect("a hint").1;
    assert!(hint.contains("radius"), "{text}");
}

/// The hook marks only the first result: the smaller radius cures it.
#[test]
fn a_fillet_that_the_smaller_radius_cures_has_the_note() {
    inject_unmeshable(1);
    let m = ok(BOX);
    assert_eq!(rounded_as(&m).len(), 1, "notes: {:?}", m.notes);
    let want = 4000.0 - 10.0 * 1.9998 * 1.9998 * (1.0 - PI / 4.0);
    let got = volume(&m);
    assert!((got - want).abs() <= 1e-9 * want, "{got}, expected {want}");
}

#[test]
fn a_good_fillet_keeps_its_volume_and_has_no_note() {
    let (runs, faces) = fillet_triangulations();
    let nudges = fillet_nudges();
    let m = ok(BOX);
    assert_eq!(fillet_nudges(), nudges);
    assert!(rounded_as(&m).is_empty(), "notes: {:?}", m.notes);
    let want = 4000.0 - 10.0 * 4.0 * (1.0 - PI / 4.0);
    let got = volume(&m);
    assert!((got - want).abs() <= 1e-9 * want, "{got}, expected {want}");
    // One result: at most one run, on the faces the fillet made or changed.
    let after = fillet_triangulations();
    assert!(after.0 - runs <= 1, "{} runs", after.0 - runs);
    assert!(after.1 - faces <= 5, "{} faces", after.1 - faces);
}

/// `A` needs two fillet calls (R2 and R1.9998), so at most two triangulation runs.
#[test]
fn a_reproducer_triangulates_each_result_once() {
    let (runs, _) = fillet_triangulations();
    let calls = long_calls("fillet");
    ok(A);
    let runs = fillet_triangulations().0 - runs;
    let calls = long_calls("fillet") - calls;
    assert_eq!(calls, 2);
    assert!((1..=2).contains(&runs), "{runs} runs");
}

/// `max_fillet` counts a radius that `fillet` cures as one that works: the result stays within
/// `tol` = 0.01 below the limit 20, the width of the faces beside the edge.
#[test]
fn max_fillet_does_not_stop_at_a_radius_that_fillet_cures() {
    inject_unmeshable(1);
    let m = ok("b = box(20, 20, 10)\n\
         r = b.edges(\"|Z\", min_x=19, min_y=19).max_fillet()\n\
         result = box(r, 1, 1)\n");
    let got = volume(&m);
    assert!((19.99 - 1e-9..20.0).contains(&got), "max_fillet {got}");
}

/// A chamfer of 2 on the edges of `B` has the same defect without a hook.
#[test]
fn a_chamfer_with_such_a_face_is_the_same_error() {
    let e = err(&B.replace("fillet(2)", "chamfer(2)"));
    let text = e.to_string();
    assert_eq!(e.line, 6, "{text}");
    assert!(text.contains("`chamfer`"), "{text}");
    assert!(text.contains("cannot be triangulated"), "{text}");
    assert!(text.contains("face at (8, "), "{text}");
    let hint = text.split_once("Hint: ").expect("a hint").1;
    assert!(hint.contains("distance"), "{text}");
    assert!(!text.contains("rounded as"), "{text}");
    // A chamfer without such a face works.
    let m = ok(&BOX.replace("fillet(2)", "chamfer(2)"));
    let want = 4000.0 - 10.0 * 2.0;
    let got = volume(&m);
    assert!((got - want).abs() <= 1e-9 * want, "{got}, expected {want}");
}

#[test]
fn spec_states_the_check() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    assert!(
        spec.contains("cannot be triangulated"),
        "grammar/cad.ebnf does not state the check"
    );
}
