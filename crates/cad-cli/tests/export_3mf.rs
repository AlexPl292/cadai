//! T161: `cad export <file.cad> <out.3mf>`, read back by the reference reader.
//!
//! Reference reader: lib3mf (3MF Consortium) through `oracle/read_3mf.py`, run with `uv`.
//! Without `uv` on PATH the test says so and checks only the ZIP signature; the owner's gate
//! has `uv`.
//!
//! Provenance of expected values: analytic, written next to each value. The CLI meshes with
//! the deflection d = 1e-3 · bbox diagonal; the mesh lies within d of the surface, so
//! |V_mesh − V| ≤ A·d (A = surface area) and the bbox is within d.

use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

/// Plate 40×20×5 minus a cylinder r 3 through it at (20, 10).
const PLATE: &str = "plate = box(40, 20, 5)\n\
                     hole = cylinder(3, 5).translate([20, 10, 0])\n\
                     result = plate - hole\n";
/// Two separate boxes: 10³ at the origin, 5³ at x 20..25.
const TWO: &str = "a = box(10, 10, 10)\n\
                   b = box(5, 5, 5).translate([20, 0, 0])\n\
                   result = group([a, b])\n";

fn dir(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("export_3mf")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Writes `src`, exports it to `out_name`, asserts success; returns the output path.
fn export(test: &str, src: &str, out_name: &str) -> PathBuf {
    let d = dir(test);
    let f = d.join("part.cad");
    std::fs::write(&f, src).unwrap();
    let out = d.join(out_name);
    let o: Output = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(["export", f.to_str().unwrap(), out.to_str().unwrap()])
        .output()
        .expect("run cad");
    assert_eq!(
        o.status.code(),
        Some(0),
        "stdout:\n{}\nstderr:\n{}",
        text(&o.stdout),
        text(&o.stderr)
    );
    assert!(text(&o.stdout).contains("wrote"), "{}", text(&o.stdout));
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(
        &bytes[0..4],
        b"PK\x03\x04",
        "ZIP local file header signature"
    );
    out
}

/// lib3mf's view of `path`, or None without `uv`.
fn reference(path: &Path) -> Option<Value> {
    let oracle = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../oracle");
    let o = match Command::new("uv")
        .args(["run", "-q", "--project"])
        .arg(&oracle)
        .arg("python")
        .arg(oracle.join("read_3mf.py"))
        .arg(path)
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            eprintln!("T161: `uv` not runnable ({e}); lib3mf reference check not run");
            return None;
        }
    };
    assert!(
        o.status.success(),
        "lib3mf must read the file:\n{}",
        text(&o.stderr)
    );
    Some(serde_json::from_str(&text(&o.stdout)).unwrap())
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap()
}

fn assert_object(what: &str, o: &Value, lo: [f64; 3], hi: [f64; 3], vol: f64, area: f64, d: f64) {
    assert_eq!(o["manifold"], true, "{what}: closed and oriented: {o}");
    let v = f(&o["volume"]);
    assert!(
        (v - vol).abs() <= area * d,
        "{what}: volume {v}, expected {vol} ± {}",
        area * d
    );
    for i in 0..3 {
        let l = f(&o["bbox"]["min"][i]);
        let h = f(&o["bbox"]["max"][i]);
        assert!(
            (l - lo[i]).abs() <= d,
            "{what}: bbox min[{i}] {l} vs {}",
            lo[i]
        );
        assert!(
            (h - hi[i]).abs() <= d,
            "{what}: bbox max[{i}] {h} vs {}",
            hi[i]
        );
    }
}

#[test]
fn plate_with_hole_reads_back_in_lib3mf() {
    let out = export("plate", PLATE, "plate.3mf");
    let Some(r) = reference(&out) else { return };
    assert_eq!(r["unit"], "millimeter", "{r}");
    assert_eq!(r["build_items"], 1, "{r}");
    let objs = r["objects"].as_array().unwrap();
    assert_eq!(objs.len(), 1, "{r}");
    // analytic: d = 1e-3·√(40² + 20² + 5²); V = 40·20·5 − π·3²·5 = 4000 − 45π;
    // A = 2(40·20 − 9π) + 2·5·(40 + 20) + 2π·3·5 = 2200 − 18π + 30π = 2200 + 12π.
    let d = 1e-3 * (1600.0_f64 + 400.0 + 25.0).sqrt();
    assert_object(
        "plate",
        &objs[0],
        [0.0; 3],
        [40.0, 20.0, 5.0],
        4000.0 - 45.0 * PI,
        2200.0 + 12.0 * PI,
        d,
    );
}

#[test]
fn two_solids_are_two_objects_in_lib3mf() {
    let out = export("two", TWO, "TWO.3MF");
    let Some(r) = reference(&out) else { return };
    assert_eq!(r["unit"], "millimeter", "{r}");
    assert_eq!(r["build_items"], 2, "{r}");
    let mut objs: Vec<Value> = r["objects"].as_array().unwrap().clone();
    assert_eq!(objs.len(), 2, "one object per solid: {r}");
    objs.sort_by(|a, b| f(&a["volume"]).total_cmp(&f(&b["volume"])));
    // analytic: bbox 0..25 × 0..10 × 0..10, d = 1e-3·√(25² + 10² + 10²);
    // box 5³: V 125, A 150; box 10³: V 1000, A 600.
    let d = 1e-3 * (625.0_f64 + 100.0 + 100.0).sqrt();
    assert_object(
        "small box",
        &objs[0],
        [20.0, 0.0, 0.0],
        [25.0, 5.0, 5.0],
        125.0,
        150.0,
        d,
    );
    assert_object("big box", &objs[1], [0.0; 3], [10.0; 3], 1000.0, 600.0, d);
}

#[test]
fn usage_names_3mf() {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("help")
        .output()
        .unwrap();
    assert!(text(&o.stdout).contains(".3mf"), "{}", text(&o.stdout));
}
