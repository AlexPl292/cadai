//! T296 acceptance checks: a face whose triangulation does not cover it is refused like a
//! face without triangles, never exported silently.
//!
//! Reproducer `REPRO` (reduced from ModelMania 2013 P2, bench run 2026-12-28-2354, session
//! `cadai-job-76483-10`): the concave R1.5 round where the arm's underside meets the R20
//! boss is made as a ring about the boss axis (`boss_ring_fillet`). The union of the ring
//! merged the unselected radius-10 boss wall at (22, −36), three faces with axes +Z and −Z,
//! into one face, and OCCT 7.9 triangulated that face as a twisted surface: the STL held
//! 5.7 % less volume than the solid, though BRepCheck_Analyzer accepted it.
//!
//! Provenance of expected values:
//! - `REPRO_VOLUME`: build123d (OCP 8.0) on cadai's STEP of `f1` (`REPRO` with
//!   `result = f1`): `cd oracle && F1=<f1.step> uv run measure.py \
//!   ../crates/cad-lang/tests/oracle/boss_ring_merged_wall.py`. OCP cannot round these edges
//!   itself, so the script builds the round as the R1.5 corner section revolved about the
//!   boss axis, clipped to the outline of the plane face the five edges bound, and adds it to
//!   `f1`. Cross-check (`T296_CHECK=1`): the clipped ring as a polar sum over that plane
//!   face of the section height, 30.0968, against build123d's 30.1314; `f1` 48401.6986 plus
//!   30.1314 gives 48431.8300.
//! - Box cases: analytic. A round of radius r on an edge of length h between two faces at a
//!   right angle removes h · r²(1 − π/4); a union of disjoint-volume boxes adds their volumes.

use std::collections::HashMap;
use std::f64::consts::PI;

use cad_kernel::step_check::step_roundtrip;
use cad_kernel::testing::{fillet_triangulations, inject_mesh_area_miss};
use cad_kernel::{Kernel, Mesh, OcctKernel, OcctShape};
use cad_lang::{eval, fillet_nudges, LangError, Model};

const K: OcctKernel = OcctKernel;

const REPRO: &str = "H = 20
T = 12
w = 3
R = 80
ra = 10
ro = 20
ax = -70
bx = 22
by = -36
d1t = R + ra
d2t = R + ro
at_ = (d1t * d1t - d2t * d2t + 70 * 70) / (2 * 70)
ctx = ax + at_
cty = sqrt(d1t * d1t - at_ * at_)
Dr = sqrt(bx * bx + by * by)
ar = (d2t * d2t - d1t * d1t + Dr * Dr) / (2 * Dr)
hr = sqrt(d2t * d2t - ar * ar)
erx = bx / Dr
ery = by / Dr
crx = ar * erx - hr * ery
cry = ar * ery + hr * erx
Db = sqrt((bx - ax) * (bx - ax) + by * by)
hb = sqrt(d1t * d1t - Db * Db / 4)
ebx = (bx - ax) / Db
eby = by / Db
cbx = (ax + bx) / 2 + hb * eby
cby = by / 2 - hb * ebx
discs = circle(ra, at=[ax, 0]) + circle(ro) + circle(ra, at=[bx, by])
tat = [ax + ra * (ctx - ax) / d1t, ra * cty / d1t]
tot = [ro * ctx / d2t, ro * cty / d2t]
tor = [ro * crx / d2t, ro * cry / d2t]
tbr = [bx + ra * (crx - bx) / d1t, by + ra * (cry - by) / d1t]
tbb = [bx + ra * (cbx - bx) / d1t, by + ra * (cby - by) / d1t]
tab = [ax + ra * (cbx - ax) / d1t, ra * cby / d1t]
core = polygon([[ax, 0], tat, tot, [0, 0], tor, tbr, [bx, by], tbb, tab])
web = core - circle(R, at=[ctx, cty]) - circle(R, at=[crx, cry]) - circle(R, at=[cbx, cby]) + discs
arm = extrude(web, T)
bosses = cylinder(ra, H).move(ax, 0, 0) + cylinder(ro, H).move(0, 0, -4) + cylinder(ra, H).move(bx, by, -8)
body = arm + bosses
pk = offset2d(web, -w) - discs
cb = sqrt(cbx * cbx + cby * cby)
ux = cbx / cb
uy = cby / cb
lefthalf = polygon([[0, 0], [300 * ux, 300 * uy], [-300, 300 * uy], [-300, 100], [0, 100]])
pocketL = extrude(pk & lefthalf, T - w)
cut = body - pocketL
f1 = cut.edges(created_by=pocketL, concave=true).fillet(1.5)
result = f1.edges(concave=true, created_by=arm, radius=20, max_z=1).fillet(1.5)
";

const REPRO_VOLUME: f64 = 48431.83033687072;

/// One vertical edge of a box, the one at (20, 20).
const BOX: &str = "b = box(20, 20, 10)\n\
    result = b.edges(\"|Z\", min_x=19, min_y=19).fillet(2)\n";

/// A box centered on top of a bigger box: the union changes only the top of the lower box.
const GUARD: &str = "a = box(20, 20, 10)\n\
    b = box(10, 10, 10).move(5, 5, 10)\n\
    result = a + b\n";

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

/// The point after `face at (` in `text`.
fn face_point(text: &str) -> [f64; 3] {
    let (_, rest) = text
        .split_once("face at (")
        .unwrap_or_else(|| panic!("no face position in: {text}"));
    let (inner, _) = rest.split_once(')').unwrap();
    let v: Vec<f64> = inner.split(", ").map(|n| n.parse().unwrap()).collect();
    [v[0], v[1], v[2]]
}

fn rounded_as(m: &Model<OcctShape>) -> Vec<&String> {
    m.notes
        .iter()
        .filter(|n| n.contains("rounded as"))
        .collect()
}

/// Criterion 1: one valid solid, a closed STL within 0.2 % of its volume, a STEP that passes
/// the round trip, and the oracle's volume within 1e-4.
#[test]
fn the_reproducer_exports_a_mesh_that_holds_its_volume() {
    let m = ok(REPRO);
    let shape = m.result();
    let got = volume(&m);
    assert!(
        (got - REPRO_VOLUME).abs() <= 1e-4 * REPRO_VOLUME,
        "volume {got}, expected {REPRO_VOLUME}"
    );
    let mesh = export_mesh(shape);
    let meshed = closed_mesh_volume(&mesh);
    assert!(
        (meshed - got).abs() <= 2e-3 * got,
        "mesh volume {meshed}, solid volume {got}"
    );
    let dir = std::env::temp_dir().join(format!("cadai-t296-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    cad_kernel::export::write_stl(&mesh, &dir.join("part.stl")).unwrap();
    let step = dir.join("part.step");
    K.export_step(shape, &step).unwrap();
    step_roundtrip(&K, shape, &step).unwrap_or_else(|e| panic!("{e}"));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Criterion 2, error path: the hook makes every face of both runs (R2, then R1.9998) fail
/// the area test; the statement is the error of a face that cannot be triangulated, and it
/// names the face and the miss.
#[test]
fn a_fillet_whose_faces_miss_at_both_radii_is_an_error_that_names_the_face() {
    inject_mesh_area_miss(2);
    let nudges = fillet_nudges();
    let e = err(BOX);
    inject_mesh_area_miss(0);
    assert_eq!(fillet_nudges() - nudges, 1, "one retry");
    let text = e.to_string();
    assert_eq!(e.line, 2, "{text}");
    // The method name, counted with `awk '{print index($0, "fillet")}'`.
    assert_eq!(e.col, 44, "{text}");
    assert!(text.contains("cannot be triangulated"), "{text}");
    assert!(text.contains("does not cover"), "{text}");
    assert!(text.contains("its triangles have area"), "{text}");
    // A face of the result: inside the box 20 × 20 × 10.
    let p = face_point(&text);
    assert!(
        (0.0..=20.0).contains(&p[0]) && (0.0..=20.0).contains(&p[1]),
        "{p:?}: {text}"
    );
    assert!((0.0..=10.0).contains(&p[2]), "{p:?}: {text}");
    let hint = text.split_once("Hint: ").expect("a hint").1;
    assert!(hint.contains("radius"), "{text}");
}

/// Criterion 2, retry: a miss on the first run only takes the path of a face without
/// triangles, the round at R · (1 − 1e-4) with its note.
#[test]
fn a_fillet_whose_faces_miss_once_is_rounded_at_the_smaller_radius() {
    inject_mesh_area_miss(1);
    let m = ok(BOX);
    inject_mesh_area_miss(0);
    let notes = rounded_as(&m);
    assert_eq!(notes.len(), 1, "notes: {:?}", m.notes);
    assert!(notes[0].contains("cannot be triangulated"), "{}", notes[0]);
    let want = 4000.0 - 10.0 * 1.9998 * 1.9998 * (1.0 - PI / 4.0);
    let got = volume(&m);
    assert!((got - want).abs() <= 1e-9 * want, "{got}, expected {want}");
}

/// Criterion 3: the boolean face check runs the same test. Every run misses: the retries
/// (fuzzy, glue, split seams) do not cure it, and the error names the face the union changed,
/// the top of the lower box at z = 10.
#[test]
fn a_union_whose_faces_always_miss_is_an_error_that_names_the_face() {
    inject_mesh_area_miss(1000);
    let e = err(GUARD);
    inject_mesh_area_miss(0);
    let text = e.to_string();
    assert_eq!(e.line, 3, "{text}");
    // The operator, counted with `awk '{print index($0, "+")}'`.
    assert_eq!(e.col, 12, "{text}");
    assert!(text.contains("cannot be triangulated"), "{text}");
    assert!(text.contains("does not cover"), "{text}");
    let p = face_point(&text);
    assert!((p[2] - 10.0).abs() < 1e-9, "{p:?}: {text}");
}

/// Criterion 3: a miss on the plain union only is cured by the first retry, with the retry
/// warning, and the result is the exact one.
#[test]
fn a_union_whose_faces_miss_once_is_retried() {
    inject_mesh_area_miss(1);
    let m = ok(GUARD);
    inject_mesh_area_miss(0);
    let retried = m
        .warnings
        .iter()
        .filter(|w| {
            w.message.contains("needed a retry") && w.message.contains("could not be triangulated")
        })
        .count();
    assert_eq!(retried, 1, "warnings: {:?}", m.warnings);
    let got = volume(&m);
    assert!((got - 5000.0).abs() <= 1e-9 * 5000.0, "{got}");
}

/// Criterion 4: a fillet whose faces all triangulate keeps its analytic volume, has no note,
/// and makes one triangulation run (the run of the face check, as before the area test).
#[test]
fn a_good_fillet_keeps_its_volume_and_makes_one_triangulation_run() {
    let (runs, _) = fillet_triangulations();
    let nudges = fillet_nudges();
    let m = ok(BOX);
    let runs = fillet_triangulations().0 - runs;
    assert_eq!(runs, 1, "{runs} runs");
    assert_eq!(fillet_nudges(), nudges);
    assert!(m.notes.is_empty(), "notes: {:?}", m.notes);
    let want = 4000.0 - 10.0 * 4.0 * (1.0 - PI / 4.0);
    let got = volume(&m);
    assert!((got - want).abs() <= 1e-9 * want, "{got}, expected {want}");
}
