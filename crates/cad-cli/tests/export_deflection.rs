//! T303: `cad export --tolerance T --angle A` sets the linear (mm) and angular (degrees)
//! deflection of a mesh export (STL, 3MF, GLB; MCP `export` arguments `tolerance`, `angle`).
//!
//! Provenance of expected values: analytic.
//! - cylinder(10, 10): r 10, h 10, bbox 20 × 20 × 10, diagonal 30. The mesh of the side is an
//!   inscribed polygon prism with the exact top and bottom circles' nodes, so its volume is
//!   (polygon area) · 10. A sag ≤ s keeps the polygon outside the circle of radius 10 − s:
//!   π·(10 − s)²·10 ≤ V ≤ π·10²·10.
//! - Default deflection: linear 1e-3 · 30 = 0.03 mm, angular 0.3 rad = 17.1887°.
//! - `--tolerance 0.01 --angle 5`: sag ≤ 0.01, so π·9.99²·10 ≈ 3135.31 ≤ V ≤ π·100·10.
//! - The default mesh already lies inside that bound: measured V 3135.45 (228 triangles,
//!   ~57 sides; the mesher makes more sides than sag 0.03 needs). So the check that tells
//!   the flags from the default uses `--tolerance 0.002`: V ≥ π·9.998²·10 ≈ 3140.3, above
//!   the default mesh's volume.

use std::collections::HashMap;
use std::f64::consts::PI;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use cad_cli::{export_with, mesh_options, MeshOptions};
use cad_kernel::preview::{Layout, View};
use cad_kernel::testing::inject_mesh_area_miss;
use cad_kernel::OcctKernel;
use serde_json::{json, Value};

const CYL: &str = "result = cylinder(10, 10)\n";

fn dir(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("export_deflection")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Runs `cad export part.cad <out_name> <extra>` on `CYL` in `d`; returns (output, path).
fn export(d: &Path, out_name: &str, extra: &[&str]) -> (Output, PathBuf) {
    let f = d.join("part.cad");
    std::fs::write(&f, CYL).unwrap();
    let out = d.join(out_name);
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(["export", f.to_str().unwrap(), out.to_str().unwrap()])
        .args(extra)
        .output()
        .expect("run cad");
    (o, out)
}

fn assert_ok(o: &Output) {
    assert_eq!(
        o.status.code(),
        Some(0),
        "stdout:\n{}\nstderr:\n{}",
        text(&o.stdout),
        text(&o.stderr)
    );
}

/// Triangles of a binary STL.
fn read_stl(path: &Path) -> Vec<[[f32; 3]; 3]> {
    let bytes = std::fs::read(path).unwrap();
    let n = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 84 + 50 * n, "binary STL size");
    let f = |o: usize| f32::from_le_bytes(bytes[o..o + 4].try_into().unwrap());
    (0..n)
        .map(|t| {
            let b = 84 + 50 * t + 12;
            [0, 1, 2].map(|i| [f(b + 12 * i), f(b + 12 * i + 4), f(b + 12 * i + 8)])
        })
        .collect()
}

/// Every edge (by exact corner coordinates) lies on exactly two triangles, in opposite
/// directions.
fn assert_closed(tris: &[[[f32; 3]; 3]]) {
    let key = |p: [f32; 3]| p.map(f32::to_bits);
    let mut edges: HashMap<([u32; 3], [u32; 3]), i32> = HashMap::new();
    for t in tris {
        for i in 0..3 {
            let (a, b) = (key(t[i]), key(t[(i + 1) % 3]));
            *edges.entry((a, b)).or_default() += 1;
        }
    }
    for ((a, b), n) in &edges {
        assert_eq!(*n, 1, "edge {a:?}-{b:?} used {n} times in one direction");
        assert_eq!(
            edges.get(&(*b, *a)),
            Some(&1),
            "edge {a:?}-{b:?} has no opposite"
        );
    }
}

/// Divergence theorem: Σ v0 · (v1 × v2) / 6.
fn volume(tris: &[[[f32; 3]; 3]]) -> f64 {
    tris.iter()
        .map(|t| {
            let p = t.map(|v| v.map(f64::from));
            let c = [
                p[1][1] * p[2][2] - p[1][2] * p[2][1],
                p[1][2] * p[2][0] - p[1][0] * p[2][2],
                p[1][0] * p[2][1] - p[1][1] * p[2][0],
            ];
            (p[0][0] * c[0] + p[0][1] * c[1] + p[0][2] * c[2]) / 6.0
        })
        .sum()
}

/// The number after `label ` in `line`, up to `unit`.
fn number_after(line: &str, label: &str, unit: &str) -> f64 {
    let (_, rest) = line
        .split_once(label)
        .unwrap_or_else(|| panic!("no `{label}` in: {line}"));
    let (n, _) = rest
        .trim_start()
        .split_once(unit)
        .unwrap_or_else(|| panic!("no `{unit}` after `{label}` in: {line}"));
    n.trim()
        .parse()
        .unwrap_or_else(|e| panic!("`{n}` after `{label}`: {e}: {line}"))
}

/// The report line names the linear deflection `lin` mm and the angular deflection `ang`°.
fn assert_names_deflection(line: &str, lin: f64, ang: f64) {
    assert!(line.contains("wrote "), "{line}");
    let l = number_after(line, "linear deflection", "mm");
    let a = number_after(line, "angular deflection", "°");
    assert!(
        (l - lin).abs() <= 1e-6 * lin.max(1.0),
        "linear {l} vs {lin}: {line}"
    );
    assert!((a - ang).abs() <= 1e-4, "angular {a} vs {ang}: {line}");
}

/// π·(10 − s)²·10: the lower volume bound at sag `s` (analytic).
fn lower(s: f64) -> f64 {
    PI * (10.0 - s) * (10.0 - s) * 10.0
}

/// Exports `CYL` to STL with linear deflection `tol` and angle 5°; checks the report, that
/// the mesh is closed and that π·(10 − tol)²·10 ≤ V ≤ π·100·10.
fn fine_stl(test: &str, tol: &str) {
    let d = dir(test);
    let (o, out) = export(&d, "c.stl", &["--tolerance", tol, "--angle", "5"]);
    assert_ok(&o);
    let s: f64 = tol.parse().unwrap();
    assert_names_deflection(&text(&o.stdout), s, 5.0);
    let tris = read_stl(&out);
    assert_closed(&tris);
    let v = volume(&tris);
    let upper = PI * 100.0 * 10.0;
    // f32 coordinates (~1e-6 relative) move V by far less than 1e-3.
    assert!(
        v >= lower(s) - 1e-3 && v <= upper + 1e-3,
        "V {v} not in [{}, {upper}]",
        lower(s)
    );
}

#[test]
fn stl_with_tolerance_and_angle_is_a_closed_fine_mesh() {
    fine_stl("stl_fine", "0.01");
    fine_stl("stl_finer", "0.002");
}

#[test]
fn default_stl_is_coarser_and_names_the_default_deflection() {
    let d = dir("stl_default");
    let (o, out) = export(&d, "c.stl", &[]);
    assert_ok(&o);
    assert_names_deflection(&text(&o.stdout), 0.03, 0.3_f64.to_degrees());
    let v = volume(&read_stl(&out));
    assert!(v < lower(0.002), "default V {v} not below {}", lower(0.002));
}

/// The flags reach the 3MF and GLB writers: a finer mesh has more triangles, so a larger
/// file; the report names the deflection.
#[test]
fn three_mf_and_glb_take_the_flags() {
    for name in ["c.3mf", "c.glb"] {
        let d = dir(&format!("fmt_{name}"));
        let (o, coarse) = export(&d, &format!("coarse_{name}"), &[]);
        assert_ok(&o);
        let (o, fine) = export(
            &d,
            &format!("fine_{name}"),
            &["--tolerance", "0.01", "--angle", "5"],
        );
        assert_ok(&o);
        assert_names_deflection(&text(&o.stdout), 0.01, 5.0);
        let (a, b) = (
            std::fs::metadata(&coarse).unwrap().len(),
            std::fs::metadata(&fine).unwrap().len(),
        );
        assert!(b > a, "{name}: fine {b} bytes, default {a}");
    }
}

#[test]
fn bad_values_name_the_flag_and_the_range() {
    let d = dir("bad");
    let cases: &[(&[&str], &str, &[&str])] = &[
        (&["--tolerance", "0"], "--tolerance", &["greater than 0"]),
        (&["--tolerance", "-0.1"], "--tolerance", &["greater than 0"]),
        (&["--tolerance", "fine"], "--tolerance", &["greater than 0"]),
        (&["--angle", "0"], "--angle", &["0", "90"]),
        (&["--angle", "-5"], "--angle", &["0", "90"]),
        (&["--angle", "91"], "--angle", &["0", "90"]),
        (&["--angle", "x"], "--angle", &["0", "90"]),
    ];
    for (args, flag, words) in cases {
        let (o, out) = export(&d, "c.stl", args);
        let err = text(&o.stderr);
        assert_ne!(o.status.code(), Some(0), "{args:?} must fail");
        assert!(!err.contains("usage:"), "{args:?}: a usage error: {err}");
        assert!(err.contains(flag), "{args:?}: {err}");
        for w in *words {
            assert!(err.contains(w), "{args:?}: `{w}` missing: {err}");
        }
        assert!(!out.exists(), "{args:?}: a file was written");
    }
}

#[test]
fn a_deflection_with_step_is_an_error() {
    let d = dir("step");
    for flag in ["--tolerance", "--angle"] {
        let (o, out) = export(&d, "c.step", &[flag, "1"]);
        let err = text(&o.stderr);
        assert_ne!(o.status.code(), Some(0), "{flag} with STEP must fail");
        assert!(!err.contains("usage:"), "{flag}: a usage error: {err}");
        for w in [flag, "STEP", "exact", "mesh format"] {
            assert!(err.contains(w), "{flag}: `{w}` missing: {err}");
        }
        assert!(!out.exists(), "{flag}: a file was written");
    }
}

#[test]
fn help_lists_both_flags() {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("help")
        .output()
        .unwrap();
    assert_ok(&o);
    let t = text(&o.stdout);
    assert!(t.contains("--tolerance"), "{t}");
    assert!(t.contains("--angle"), "{t}");
}

/// The cover check of the export mesh runs with the requested deflection.
#[test]
fn the_cover_check_runs_at_the_requested_deflection() {
    let k = OcctKernel;
    let m = cad_lang::eval(&k, CYL).unwrap();
    let d = dir("cover");
    let opts = mesh_options(Some("0.01"), Some("5"), "--").unwrap();
    assert_eq!(
        opts,
        MeshOptions {
            tolerance: Some(0.01),
            angle: Some(5.0),
            prefix: "--"
        }
    );
    let path = d.join("c.stl");
    inject_mesh_area_miss(1);
    let r = export_with(&k, m.result(), &path, Layout::Single(View::Iso), true, opts);
    inject_mesh_area_miss(0);
    let Err(e) = r else {
        panic!("the export succeeded");
    };
    assert!(e.contains("does not cover"), "{e}");
    // The failed mesh call names the deflection it ran with: 0.01 mm and 5° in rad.
    assert!(e.contains("tolerance 0.01"), "{e}");
    assert!(e.contains(&format!("{:?}", 5f64.to_radians())), "{e}");
    assert!(!path.exists());
}

/// One `tools/call` of `cad mcp`: (isError, text).
fn mcp_calls(calls: &[(&str, Value)]) -> Vec<(bool, String)> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("mcp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    let mut send = |id: i64, method: &str, params: Value| -> Value {
        let msg = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(stdin, "{msg}").unwrap();
        stdin.flush().unwrap();
        let mut line = String::new();
        stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap()
    };
    send(
        1,
        "initialize",
        json!({"protocolVersion": "2025-06-18", "capabilities": {},
               "clientInfo": {"name": "test", "version": "0"}}),
    );
    let out = calls
        .iter()
        .enumerate()
        .map(|(i, (tool, args))| {
            let r = send(
                i as i64 + 2,
                "tools/call",
                json!({"name": tool, "arguments": args}),
            );
            let res = &r["result"];
            let t = res["content"]
                .as_array()
                .map(|c| {
                    c.iter()
                        .filter_map(|x| x["text"].as_str())
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .unwrap_or_else(|| r.to_string());
            (
                res["isError"].as_bool().unwrap_or(r.get("error").is_some()),
                t,
            )
        })
        .collect();
    let _ = child.kill();
    let _ = child.wait();
    out
}

#[test]
fn mcp_export_takes_tolerance_and_angle() {
    let d = dir("mcp");
    let path = d.join("c.stl");
    let bad = d.join("bad.stl");
    let r = mcp_calls(&[
        ("eval", json!({"source": CYL})),
        (
            "export",
            json!({"path": path.to_str().unwrap(), "tolerance": 0.002, "angle": 5}),
        ),
        (
            "export",
            json!({"path": bad.to_str().unwrap(), "tolerance": 0}),
        ),
        (
            "export",
            json!({"path": bad.to_str().unwrap(), "angle": 120}),
        ),
    ]);
    assert!(!r[0].0, "{}", r[0].1);
    assert!(!r[1].0, "{}", r[1].1);
    assert_names_deflection(&r[1].1, 0.002, 5.0);
    let v = volume(&read_stl(&path));
    assert!(v >= lower(0.002) - 1e-3, "MCP V {v}");
    assert!(r[2].0 && r[2].1.contains("tolerance"), "{}", r[2].1);
    assert!(r[3].0 && r[3].1.contains("angle"), "{}", r[3].1);
    assert!(r[3].1.contains("90"), "{}", r[3].1);
    assert!(!bad.exists());
}

/// Review: an MCP export that cannot use `tolerance` or `angle` (no `path`: the inline
/// preview; a slicing path) says so in its text instead of ignoring them.
#[test]
fn mcp_export_does_not_drop_the_deflection_silently() {
    let d = dir("mcp_unused");
    let gcode = d.join("c.gcode");
    let r = mcp_calls(&[
        ("eval", json!({"source": CYL})),
        ("export", json!({"tolerance": 0.001})),
        ("export", json!({"angle": 5})),
        (
            "export",
            json!({"path": gcode.to_str().unwrap(), "printer": "P", "tolerance": 0.01}),
        ),
    ]);
    assert!(!r[0].0, "{}", r[0].1);
    assert!(r[1].1.contains("tolerance"), "preview: {}", r[1].1);
    assert!(r[2].1.contains("angle"), "preview: {}", r[2].1);
    assert!(r[3].1.contains("tolerance"), "slice: {}", r[3].1);
}
