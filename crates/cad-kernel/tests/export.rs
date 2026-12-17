//! T023 acceptance checks: STEP round trip, binary STL, GLB, missing-directory errors.
//!
//! Provenance of expected values:
//! - "analytic": closed-form formula written next to the value.
//! - "oracle hole.py": `uv run --project oracle python oracle/measure.py
//!   tests/oracle/hole.py` (build123d 0.14.0), for topology counts.
//!
//! The file readers below follow the published formats (binary STL: 80-byte header, u32
//! count, 50 bytes per triangle; GLB: glTF 2.0 spec §4.4), not cadai's writer.

use std::f64::consts::PI;
use std::path::{Path, PathBuf};

use cad_kernel::export::{write_glb, write_stl};
use cad_kernel::{Kernel, KernelError, Metrics, OcctKernel, OcctShape};

const K: OcctKernel = OcctKernel;
/// Linear deflection for the mesh checks, mm.
const TOL: f64 = 0.01;

/// Decodes one little-endian accessor component.
type Decoder = Box<dyn Fn(&[u8]) -> f64>;

fn assert_close(what: &str, got: f64, expected: f64, rel: f64) {
    let tol = rel * expected.abs().max(1.0);
    assert!(
        (got - expected).abs() <= tol,
        "{what}: got {got}, expected {expected} (tol {tol})"
    );
}

/// Fresh empty directory for one test.
fn out_dir(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadai-t023-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A path whose parent directory does not exist.
fn missing_dir_path(file: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("cadai-t023-missing-{}", std::process::id()))
        .join("no-such-dir")
        .join(file)
}

/// Box 10³ with a through hole of radius 2 along Z at (5, 5).
fn holed_box() -> OcctShape {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let c = K
        .translate(&K.make_cylinder(2.0, 20.0).unwrap(), [5.0, 5.0, -5.0])
        .unwrap();
    K.difference(&b, &c).unwrap()
}

// analytic: V = 10^3 - pi 2^2 10, A = 600 - 2 pi 2^2 + 2 pi 2 10 = 600 + 32 pi,
// bbox [0,0,0]-[10,10,10]; oracle hole.py: 7 faces, 15 edges.
fn holed_box_volume() -> f64 {
    1000.0 - 40.0 * PI
}
const HOLED_BOX_BBOX: ([f64; 3], [f64; 3]) = ([0.0; 3], [10.0; 3]);

/// Cylinder r = 10, h = 20: its bbox extremes lie on curved faces, so a mesh may miss them
/// by up to the deflection. analytic: V = pi 10^2 20, bbox [-10,-10,0]-[10,10,20].
fn cylinder() -> OcctShape {
    K.make_cylinder(10.0, 20.0).unwrap()
}
fn cylinder_volume() -> f64 {
    PI * 100.0 * 20.0
}
const CYLINDER_BBOX: ([f64; 3], [f64; 3]) = ([-10.0, -10.0, 0.0], [10.0, 10.0, 20.0]);

fn assert_err_words(e: KernelError, what: &str, words: &[&str]) {
    let text = e.to_string();
    for w in words {
        assert!(
            text.contains(w),
            "{what}: error must contain {w:?}, got: {text}"
        );
    }
}

// ---------- STEP ----------

fn assert_step_round_trip(
    shape: &OcctShape,
    name: &str,
    volume: f64,
    area: f64,
    bbox: ([f64; 3], [f64; 3]),
    counts: (usize, usize),
) {
    let dir = out_dir(name);
    let path = dir.join(format!("{name}.step"));
    K.export_step(shape, &path).expect("export_step");
    let text = std::fs::read_to_string(&path).expect("STEP file is text");
    assert!(
        text.starts_with("ISO-10303-21;"),
        "STEP file must start with the ISO 10303-21 header"
    );
    let back = K.import_step(&path).expect("import_step");
    let m: Metrics = K.metrics(&back).unwrap();
    let orig = K.metrics(shape).unwrap();
    assert!(m.valid, "re-imported shape must be valid");
    assert_eq!(m.solids, 1, "one solid");
    for (what, got, exp) in [
        ("volume (analytic)", m.volume, volume),
        ("volume (original)", m.volume, orig.volume),
        ("area (analytic)", m.area, area),
        ("area (original)", m.area, orig.area),
    ] {
        assert_close(what, got, exp, 1e-6);
    }
    for i in 0..3 {
        assert_close(&format!("bbox.min[{i}]"), m.bbox.min[i], bbox.0[i], 1e-6);
        assert_close(&format!("bbox.max[{i}]"), m.bbox.max[i], bbox.1[i], 1e-6);
        assert_close(
            &format!("bbox.min[{i}] (original)"),
            m.bbox.min[i],
            orig.bbox.min[i],
            1e-6,
        );
        assert_close(
            &format!("bbox.max[{i}] (original)"),
            m.bbox.max[i],
            orig.bbox.max[i],
            1e-6,
        );
    }
    assert_eq!((m.faces, m.edges), counts, "face/edge counts");
    assert_eq!(
        (m.faces, m.edges),
        (orig.faces, orig.edges),
        "same counts as the original"
    );
}

#[test]
fn step_round_trip_holed_box() {
    // analytic: see holed_box_volume; oracle hole.py: 7 faces, 15 edges
    assert_step_round_trip(
        &holed_box(),
        "holed_box",
        holed_box_volume(),
        600.0 + 32.0 * PI,
        HOLED_BOX_BBOX,
        (7, 15),
    );
}

#[test]
fn step_round_trip_cylinder() {
    // analytic: A = 2 pi 10^2 + 2 pi 10 20 = 600 pi; topology: 3 faces, 3 edges (two circles
    // and the seam), as the OCCT cylinder in core_ops (oracle cyl.py)
    assert_step_round_trip(
        &cylinder(),
        "cylinder",
        cylinder_volume(),
        600.0 * PI,
        CYLINDER_BBOX,
        (3, 3),
    );
}

#[test]
fn step_import_of_missing_file_is_a_clear_error() {
    let path = missing_dir_path("part.step");
    let e = K.import_step(&path).err().expect("must be an error");
    assert_err_words(
        e,
        "import missing",
        &[&path.display().to_string(), "does not exist"],
    );
}

// ---------- mesh ----------

/// Signed volume by the divergence theorem; positive for outward winding.
fn mesh_volume(positions: &[[f64; 3]], triangles: &[[u32; 3]]) -> f64 {
    triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| positions[i as usize]);
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6.0
        })
        .sum()
}

fn mesh_bbox(positions: &[[f64; 3]]) -> ([f64; 3], [f64; 3]) {
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for p in positions {
        for i in 0..3 {
            min[i] = min[i].min(p[i]);
            max[i] = max[i].max(p[i]);
        }
    }
    (min, max)
}

fn assert_bbox_within(what: &str, got: ([f64; 3], [f64; 3]), exp: ([f64; 3], [f64; 3]), tol: f64) {
    for i in 0..3 {
        assert!(
            (got.0[i] - exp.0[i]).abs() <= tol && (got.1[i] - exp.1[i]).abs() <= tol,
            "{what}: axis {i}: mesh bbox {:?}-{:?}, part bbox {:?}-{:?}, tolerance {tol}",
            got.0,
            got.1,
            exp.0,
            exp.1
        );
    }
}

#[test]
fn mesh_tolerance_must_be_positive() {
    for t in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let e = K.mesh(&cylinder(), t).expect_err("must be an error");
        assert_err_words(e, "mesh tolerance", &["tolerance"]);
    }
}

// ---------- STL ----------

/// Reads a binary STL: (positions of each triangle corner, triangles).
fn read_stl(path: &Path) -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
    let bytes = std::fs::read(path).expect("read STL");
    assert!(bytes.len() >= 84, "binary STL has an 84-byte prefix");
    assert!(
        !bytes.starts_with(b"solid")
            || bytes.len()
                == 84 + 50 * u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize,
        "must be binary STL, not ASCII"
    );
    let n = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(
        bytes.len(),
        84 + 50 * n,
        "file length = 84 + 50 × triangle count"
    );
    let f = |o: usize| f32::from_le_bytes(bytes[o..o + 4].try_into().unwrap()) as f64;
    let mut positions = Vec::with_capacity(3 * n);
    let mut triangles = Vec::with_capacity(n);
    for t in 0..n {
        let base = 84 + 50 * t + 12; // skip the facet normal
        for v in 0..3 {
            let o = base + 12 * v;
            positions.push([f(o), f(o + 4), f(o + 8)]);
        }
        let i = 3 * t as u32;
        triangles.push([i, i + 1, i + 2]);
    }
    (positions, triangles)
}

fn assert_stl(shape: &OcctShape, name: &str, volume: f64, bbox: ([f64; 3], [f64; 3])) {
    let dir = out_dir(name);
    let path = dir.join(format!("{name}.stl"));
    let mesh = K.mesh(shape, TOL).expect("mesh");
    write_stl(&mesh, &path).expect("write_stl");
    let (positions, triangles) = read_stl(&path);
    assert!(!triangles.is_empty(), "triangle count > 0");
    // f32 storage adds < 1e-5 mm on a 20 mm part
    assert_bbox_within("STL", mesh_bbox(&positions), bbox, TOL + 1e-5);
    let v = mesh_volume(&positions, &triangles);
    assert!(
        (v - volume).abs() <= 0.01 * volume,
        "STL mesh volume {v} must be within 1 % of {volume} (positive = outward winding)"
    );
}

#[test]
fn stl_of_holed_box() {
    assert_stl(
        &holed_box(),
        "holed_box_stl",
        holed_box_volume(),
        HOLED_BOX_BBOX,
    );
}

#[test]
fn stl_of_cylinder() {
    assert_stl(
        &cylinder(),
        "cylinder_stl",
        cylinder_volume(),
        CYLINDER_BBOX,
    );
}

// ---------- GLB ----------

/// Reads a GLB with one mesh / one triangle primitive: (JSON, positions, triangles).
fn read_glb(path: &Path) -> (serde_json::Value, Vec<[f64; 3]>, Vec<[u32; 3]>) {
    let bytes = std::fs::read(path).expect("read GLB");
    let u32_at = |o: usize| u32::from_le_bytes(bytes[o..o + 4].try_into().unwrap());
    assert!(bytes.len() >= 20, "GLB too short");
    assert_eq!(&bytes[0..4], b"glTF", "magic");
    assert_eq!(u32_at(4), 2, "glTF version");
    assert_eq!(
        u32_at(8) as usize,
        bytes.len(),
        "header length = file length"
    );
    let json_len = u32_at(12) as usize;
    assert_eq!(u32_at(16), 0x4E4F_534A, "first chunk is JSON");
    assert_eq!(json_len % 4, 0, "chunk length is 4-byte aligned");
    let json: serde_json::Value =
        serde_json::from_slice(&bytes[20..20 + json_len]).expect("JSON chunk parses");
    let bin_at = 20 + json_len;
    let bin_len = u32_at(bin_at) as usize;
    assert_eq!(u32_at(bin_at + 4), 0x004E_4942, "second chunk is BIN");
    assert_eq!(bin_at + 8 + bin_len, bytes.len(), "BIN chunk ends the file");
    let bin = &bytes[bin_at + 8..bin_at + 8 + bin_len];

    assert_eq!(json["asset"]["version"], "2.0");
    let meshes = json["meshes"].as_array().expect("meshes");
    assert_eq!(meshes.len(), 1, "one mesh");
    let prims = meshes[0]["primitives"].as_array().expect("primitives");
    assert_eq!(prims.len(), 1, "one primitive");
    let prim = &prims[0];
    let mode = prim.get("mode").and_then(|m| m.as_u64()).unwrap_or(4);
    assert_eq!(mode, 4, "triangles");

    // Reads accessor `i` as a flat list of numbers.
    let read = |i: u64| -> (Vec<f64>, &serde_json::Value) {
        let acc = &json["accessors"][i as usize];
        let view = &json["bufferViews"][acc["bufferView"].as_u64().unwrap() as usize];
        assert_eq!(view["buffer"], 0);
        let start = view.get("byteOffset").and_then(|v| v.as_u64()).unwrap_or(0) as usize
            + acc.get("byteOffset").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
        let n = acc["count"].as_u64().unwrap() as usize;
        let comps = match acc["type"].as_str().unwrap() {
            "SCALAR" => 1,
            "VEC3" => 3,
            t => panic!("unexpected accessor type {t}"),
        };
        let (size, get): (usize, Decoder) = match acc["componentType"].as_u64().unwrap() {
            5126 => (
                4,
                Box::new(|b| f32::from_le_bytes(b.try_into().unwrap()) as f64),
            ),
            5125 => (
                4,
                Box::new(|b| u32::from_le_bytes(b.try_into().unwrap()) as f64),
            ),
            5123 => (
                2,
                Box::new(|b| u16::from_le_bytes(b.try_into().unwrap()) as f64),
            ),
            c => panic!("unexpected componentType {c}"),
        };
        let stride = view
            .get("byteStride")
            .and_then(|v| v.as_u64())
            .map(|s| s as usize)
            .unwrap_or(size * comps);
        let mut out = Vec::with_capacity(n * comps);
        for e in 0..n {
            for c in 0..comps {
                let o = start + e * stride + c * size;
                out.push(get(&bin[o..o + size]));
            }
        }
        (out, acc)
    };
    let (pos, pos_acc) = read(prim["attributes"]["POSITION"].as_u64().expect("POSITION"));
    assert_eq!(pos_acc["type"], "VEC3");
    let positions: Vec<[f64; 3]> = pos.chunks(3).map(|c| [c[0], c[1], c[2]]).collect();
    // glTF requires min/max on POSITION; they must match the data
    let (lo, hi) = mesh_bbox(&positions);
    for i in 0..3 {
        assert_eq!(
            pos_acc["min"][i].as_f64().unwrap() as f32,
            lo[i] as f32,
            "accessor min"
        );
        assert_eq!(
            pos_acc["max"][i].as_f64().unwrap() as f32,
            hi[i] as f32,
            "accessor max"
        );
    }
    let (idx, _) = read(prim["indices"].as_u64().expect("indices"));
    assert_eq!(idx.len() % 3, 0);
    let triangles: Vec<[u32; 3]> = idx
        .chunks(3)
        .map(|c| [c[0] as u32, c[1] as u32, c[2] as u32])
        .collect();
    for t in &triangles {
        assert!(
            t.iter().all(|&i| (i as usize) < positions.len()),
            "index in range"
        );
    }
    (json, positions, triangles)
}

fn assert_glb(shape: &OcctShape, name: &str, bbox: ([f64; 3], [f64; 3])) {
    let dir = out_dir(name);
    let path = dir.join(format!("{name}.glb"));
    let mesh = K.mesh(shape, TOL).expect("mesh");
    write_glb(&mesh, &path).expect("write_glb");
    let (_, positions, triangles) = read_glb(&path);
    assert!(!triangles.is_empty(), "triangle count > 0");
    // positions are stored in model mm, Z up (the node matrix maps them for viewers)
    assert_bbox_within("GLB", mesh_bbox(&positions), bbox, TOL + 1e-5);
}

#[test]
fn glb_of_holed_box() {
    assert_glb(&holed_box(), "holed_box_glb", HOLED_BOX_BBOX);
}

#[test]
fn glb_of_cylinder() {
    assert_glb(&cylinder(), "cylinder_glb", CYLINDER_BBOX);
}

// ---------- missing directory ----------

#[test]
fn export_into_missing_directory_is_a_clear_error() {
    let shape = holed_box();
    let mesh = K.mesh(&shape, TOL).expect("mesh");
    for (what, path, result) in [
        ("STEP", missing_dir_path("a.step"), None),
        ("STL", missing_dir_path("a.stl"), Some(false)),
        ("GLB", missing_dir_path("a.glb"), Some(true)),
    ] {
        let r = match result {
            None => K.export_step(&shape, &path),
            Some(false) => write_stl(&mesh, &path),
            Some(true) => write_glb(&mesh, &path),
        };
        let e = r
            .err()
            .unwrap_or_else(|| panic!("{what}: must be an error"));
        let dir = path.parent().unwrap().display().to_string();
        assert_err_words(e, what, &[&dir, "does not exist", "create"]);
        assert!(!path.exists(), "{what}: no file written");
    }
}

// ---------- review checks ----------

#[test]
fn export_onto_an_existing_directory_names_the_cause() {
    let shape = holed_box();
    let mesh = K.mesh(&shape, TOL).expect("mesh");
    let dir = out_dir("onto_dir");
    for (what, kind) in [("STEP", 0), ("STL", 1), ("GLB", 2)] {
        let path = dir.join(format!("target-{what}"));
        std::fs::create_dir_all(&path).unwrap();
        let r = match kind {
            0 => K.export_step(&shape, &path),
            1 => write_stl(&mesh, &path),
            _ => write_glb(&mesh, &path),
        };
        let e = r
            .err()
            .unwrap_or_else(|| panic!("{what}: must be an error"));
        assert_err_words(e, what, &[&path.display().to_string(), "is a directory"]);
    }
}

#[test]
fn step_import_keeps_loose_shapes_next_to_one_solid() {
    // oracle solid_plus_face.py (build123d 0.14.0, file written by measure.py --step):
    // one box solid and one loose face, 7 faces in total
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/solid_plus_face.step");
    let m = K
        .metrics(&K.import_step(&path).expect("import_step"))
        .unwrap();
    assert_eq!(m.solids, 1);
    assert_eq!(m.faces, 7, "the loose face must not be dropped");
}
