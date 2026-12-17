//! T012: speaker-wall-mount STL checker.
//!
//! Provenance: every expected value below is analytic. The test mesh is a prism over the base
//! rectangle x ∈ [c−27, c+27], y ∈ [−60, 30] (prompt, item 1), cut on top by the plane with the
//! prompt's normal n = (110, −50, 146.63)/|·| through P = (c, 0, 75.29) (reference `pz`).
//! z(x, y) = 75.29 − (nx(x−c) + ny·y)/nz is linear, so the volume is base area × z(centroid).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use cad_evals::speaker_mount::{check, measure_stl, MountScore};
use serde_json::{json, Value};

type Tri = [[f64; 3]; 3];

const PZ: f64 = 75.29;
const NAMES: [&str; 6] = [
    "Mount_Shell_A_v3.stl",
    "Mount_Shell_B_v3.stl",
    "Mount_Skel_A_v3.stl",
    "Mount_Skel_B_v3.stl",
    "Mount_Full_A_v3.stl",
    "Mount_Full_B_v3.stl",
];

fn n_a() -> [f64; 3] {
    let v: [f64; 3] = [110.0, -50.0, 146.63];
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

fn z_at(c: f64, x: f64, y: f64) -> f64 {
    let n = n_a();
    PZ - (n[0] * (x - c) + n[1] * y) / n[2]
}

/// Wedge of version A with the peg centre at x = `c`, outward winding.
fn wedge(c: f64) -> Vec<Tri> {
    let (x0, x1, y0, y1) = (c - 27.0, c + 27.0, -60.0, 30.0);
    let b = [[x0, y0, 0.0], [x1, y0, 0.0], [x1, y1, 0.0], [x0, y1, 0.0]];
    let t = b.map(|p| [p[0], p[1], z_at(c, p[0], p[1])]);
    vec![
        [b[0], b[3], b[2]],
        [b[0], b[2], b[1]],
        [t[0], t[1], t[2]],
        [t[0], t[2], t[3]],
        [b[0], b[1], t[1]],
        [b[0], t[1], t[0]],
        [b[1], b[2], t[2]],
        [b[1], t[2], t[1]],
        [b[2], b[3], t[3]],
        [b[2], t[3], t[2]],
        [b[3], b[0], t[0]],
        [b[3], t[0], t[3]],
    ]
}

/// Mirror in x (version B); the winding flips to stay outward.
fn mirror(tris: &[Tri]) -> Vec<Tri> {
    let m = |p: [f64; 3]| [-p[0], p[1], p[2]];
    tris.iter().map(|t| [m(t[0]), m(t[2]), m(t[1])]).collect()
}

fn wedge_volume(c: f64) -> f64 {
    54.0 * 90.0 * z_at(c, c, -15.0)
}

fn wedge_z_max(c: f64) -> f64 {
    [
        (c - 27.0, -60.0),
        (c + 27.0, -60.0),
        (c + 27.0, 30.0),
        (c - 27.0, 30.0),
    ]
    .iter()
    .map(|&(x, y)| z_at(c, x, y))
    .fold(f64::MIN, f64::max)
}

fn binary_stl(tris: &[Tri]) -> Vec<u8> {
    let mut out = vec![0u8; 80];
    out.extend((tris.len() as u32).to_le_bytes());
    for t in tris {
        out.extend([0f32; 3].iter().flat_map(|v| v.to_le_bytes()));
        for p in t {
            out.extend(p.iter().flat_map(|v| (*v as f32).to_le_bytes()));
        }
        out.extend([0u8; 2]);
    }
    out
}

fn ascii_stl(tris: &[Tri]) -> String {
    let mut s = String::from("solid test\n");
    for t in tris {
        s.push_str(" facet normal 0 0 0\n  outer loop\n");
        for p in t {
            s.push_str(&format!(
                "   vertex {:e} {:e} {:e}\n",
                p[0] as f32, p[1] as f32, p[2] as f32
            ));
        }
        s.push_str("  endloop\n endfacet\n");
    }
    s.push_str("endsolid test\n");
    s
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadai-mount-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn close(got: f64, want: f64, rel: f64) -> bool {
    (got - want).abs() <= rel * want.abs().max(1.0)
}

/// Reference with the analytic wedge values for every variant. The peg centre is at x = −40
/// as in the real reference (`known_inconsistencies`); the prompt puts it at x = 0.
fn reference(dir: &Path, volume_scale: f64) -> PathBuf {
    let n = n_a();
    let v = wedge_volume(0.0) / 1000.0 * volume_scale;
    let r = json!({
        "units": "mm",
        "tolerance_rel": 0.03,
        "checks": {
            "pz": PZ,
            "normal_A": n,
            "face_angle_to_wall_deg": n[2].acos().to_degrees(),
            "bbox_A": {"x": [-67, -13], "y": [-60, 30], "z": [0, wedge_z_max(0.0)]},
            "bbox_B": "bbox_A mirrored in x",
            "volume_cm3": {"shell": v, "skeleton": v, "full": v}
        },
        "outputs": NAMES,
    });
    let path = dir.join("reference.json");
    fs::write(&path, r.to_string()).unwrap();
    path
}

/// Writes all six outputs: A from `a`, B from `b`.
fn write_outputs(dir: &Path, a: &[Tri], b: &[Tri]) {
    for name in NAMES {
        let tris = if name.contains("_A_") { a } else { b };
        fs::write(dir.join(name), binary_stl(tris)).unwrap();
    }
}

fn assert_all(score: &MountScore, want: [bool; 4]) {
    let got = [score.valid, score.volume, score.bbox, score.orientation];
    assert_eq!(
        got, want,
        "valid, volume, bbox, orientation: {:?}",
        score.outputs
    );
}

#[test]
fn measures_a_binary_wedge() {
    let dir = temp_dir("binary");
    let path = dir.join("w.stl");
    fs::write(&path, binary_stl(&wedge(0.0))).unwrap();
    let m = measure_stl(&path).unwrap();
    assert!(m.valid, "{:?}", m.problems);
    assert!(m.problems.is_empty());
    assert!(close(m.volume, wedge_volume(0.0), 1e-6), "{}", m.volume);
    let want_max = [27.0, 30.0, wedge_z_max(0.0)];
    for i in 0..3 {
        assert!(close(m.bbox_max[i], want_max[i], 1e-6), "{:?}", m.bbox_max);
        assert!(
            close(m.bbox_min[i], [-27.0, -60.0, 0.0][i], 1e-6),
            "{:?}",
            m.bbox_min
        );
    }
    assert!(m.footprint_x.abs() < 1e-6);
    let n = m.top_normal.expect("tilted top face");
    for i in 0..3 {
        assert!((n[i] - n_a()[i]).abs() < 1e-5, "{n:?}");
    }
    // The plane passes through P = (0, 0, PZ): offset = n · P.
    assert!((m.top_offset.unwrap() - n_a()[2] * PZ).abs() < 1e-3);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn ascii_matches_binary() {
    let dir = temp_dir("ascii");
    let path = dir.join("w.stl");
    fs::write(&path, ascii_stl(&mirror(&wedge(5.0)))).unwrap();
    let m = measure_stl(&path).unwrap();
    assert!(m.valid, "{:?}", m.problems);
    assert!(close(m.volume, wedge_volume(5.0), 1e-6), "{}", m.volume);
    assert!((m.footprint_x + 5.0).abs() < 1e-5);
    let n = m.top_normal.unwrap();
    assert!((n[0] + n_a()[0]).abs() < 1e-5, "{n:?}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rejects_meshes_that_are_not_one_closed_solid() {
    let dir = temp_dir("invalid");
    let mut open = wedge(0.0);
    open.pop();
    let mut two = wedge(0.0);
    two.extend(wedge(100.0));
    let inward: Vec<Tri> = wedge(0.0).iter().map(|t| [t[0], t[2], t[1]]).collect();
    for (name, tris, word) in [
        ("open", open, "not closed"),
        ("two", two, "2 solids"),
        ("inward", inward, "inward"),
    ] {
        let path = dir.join(format!("{name}.stl"));
        fs::write(&path, binary_stl(&tris)).unwrap();
        let m = measure_stl(&path).unwrap();
        assert!(!m.valid, "{name}");
        let text = m.problems.join("; ");
        assert!(text.contains(word), "{name}: {text}");
    }
    // Not an STL at all: an error naming the file, not a panic.
    let path = dir.join("junk.stl");
    fs::write(&path, "hello").unwrap();
    let error = measure_stl(&path).unwrap_err();
    assert!(error.contains("junk.stl"), "{error}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn passes_with_either_peg_placement() {
    // Prompt placement (peg at x = 0) and reference placement (x = −40) both pass.
    for c in [0.0, -40.0] {
        let dir = temp_dir(&format!("pass{c}"));
        let reference = reference(&dir, 1.0);
        let out = dir.join("out");
        fs::create_dir_all(&out).unwrap();
        write_outputs(&out, &wedge(c), &mirror(&wedge(c)));
        let score = check(&reference, &out).unwrap();
        assert_all(&score, [true, true, true, true]);
        assert_eq!(score.outputs.len(), 6);
        for o in &score.outputs {
            assert_eq!(o["valid"], true, "{o}");
            let pz = o["pz"].as_f64().unwrap();
            assert!((pz - PZ).abs() < 1e-3, "{o}");
        }
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn detects_wrong_volume_and_unmirrored_b() {
    let dir = temp_dir("wrong");
    let out = dir.join("out");
    fs::create_dir_all(&out).unwrap();

    // Reference volumes 5 % above the mesh: outside 3 %.
    let reference_path = reference(&dir, 1.05);
    write_outputs(&out, &wedge(0.0), &mirror(&wedge(0.0)));
    assert_all(
        &check(&reference_path, &out).unwrap(),
        [true, false, true, true],
    );

    // B built as a copy of A: its normal points to +x instead of −x.
    let reference_path = reference(&dir, 1.0);
    write_outputs(&out, &wedge(0.0), &wedge(0.0));
    assert_all(
        &check(&reference_path, &out).unwrap(),
        [true, true, true, false],
    );

    // Wedge 10 % too long in y: bbox fails (2.7 mm tolerance on the 90 mm span).
    let long: Vec<Tri> = wedge(0.0)
        .iter()
        .map(|t| t.map(|p| [p[0], if p[1] < 0.0 { -69.0 } else { p[1] }, p[2]]))
        .collect();
    write_outputs(&out, &long, &mirror(&long));
    let score = check(&reference_path, &out).unwrap();
    assert!(!score.bbox, "{:?}", score.outputs);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn missing_output_is_reported_by_name() {
    let dir = temp_dir("missing");
    let reference = reference(&dir, 1.0);
    let out = dir.join("out");
    fs::create_dir_all(&out).unwrap();
    write_outputs(&out, &wedge(0.0), &mirror(&wedge(0.0)));
    fs::remove_file(out.join("Mount_Skel_B_v3.stl")).unwrap();
    let score = check(&reference, &out).unwrap();
    assert!(!score.valid);
    let missing = score
        .outputs
        .iter()
        .find(|o| o["file"] == "Mount_Skel_B_v3.stl")
        .unwrap();
    assert_eq!(missing["valid"], false);
    assert!(
        missing["error"]
            .as_str()
            .unwrap()
            .contains("Mount_Skel_B_v3.stl"),
        "{missing}"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn real_reference_and_cli() {
    let reference = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../bench/tasks/speaker-wall-mount/reference.json");
    let empty = temp_dir("empty");
    let score = check(&reference, &empty).unwrap();
    assert_eq!(score.outputs.len(), 6);
    assert_all(&score, [false, false, false, false]);

    // CLI: exit 1 when scored but failing, the score JSON on stdout.
    let out = Command::new(env!("CARGO_BIN_EXE_check_speaker_mount"))
        .arg(&reference)
        .arg(&empty)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["valid"], false);
    assert_eq!(v["outputs"].as_array().unwrap().len(), 6);

    // A reference without `outputs` is an error naming the field (exit 2).
    let bad = empty.join("bad.json");
    fs::write(&bad, r#"{"tolerance_rel":0.03,"checks":{}}"#).unwrap();
    let error = check(&bad, &empty).unwrap_err();
    assert!(error.contains("outputs"), "{error}");
    let out = Command::new(env!("CARGO_BIN_EXE_check_speaker_mount"))
        .arg(&bad)
        .arg(&empty)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    fs::remove_dir_all(empty).unwrap();
}

#[test]
fn wrong_height_fails_orientation() {
    // Review: the top plane raised 5 mm in z has the right normal and angle, but
    // pz = 75.29 + 5 = 80.29 is outside 3 % of 75.29.
    let dir = temp_dir("height");
    let reference = reference(&dir, 1.0);
    let out = dir.join("out");
    fs::create_dir_all(&out).unwrap();
    let raise = |tris: Vec<Tri>| -> Vec<Tri> {
        tris.iter()
            .map(|t| t.map(|p| [p[0], p[1], if p[2] > 0.0 { p[2] + 5.0 } else { 0.0 }]))
            .collect()
    };
    write_outputs(&out, &raise(wedge(0.0)), &raise(mirror(&wedge(0.0))));
    let score = check(&reference, &out).unwrap();
    assert!(!score.orientation, "{:?}", score.outputs);
    let pz = score.outputs[0]["pz"].as_f64().unwrap();
    assert!((pz - (PZ + 5.0)).abs() < 1e-3, "{pz}");
    // Volume and bbox stay out of the assertion: the raise also changes them.
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn equal_area_planes_pick_the_outer_one_every_time() {
    // Review: two parallel top planes of equal area (wedges with the peg at x = 0 and
    // x = 200). The plane offset n·P grows by nx·200, so the outer plane is the x = 200 one.
    // The choice must not depend on hash order: measure many times.
    let dir = temp_dir("tie");
    let mut tris = wedge(0.0);
    tris.extend(wedge(200.0));
    let path = dir.join("two.stl");
    fs::write(&path, binary_stl(&tris)).unwrap();
    let want = n_a()[0] * 200.0 + n_a()[2] * PZ;
    for _ in 0..32 {
        let d = measure_stl(&path).unwrap().top_offset.unwrap();
        assert!((d - want).abs() < 1e-3, "{d} != {want}");
    }
    fs::remove_dir_all(dir).unwrap();
}
