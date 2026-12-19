#[test]
fn resolve_solid_references() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bench/tasks");
    for name in fs::read_to_string(root.join("order.txt")).unwrap().lines() {
        if name == "speaker-wall-mount" {
            continue;
        }
        let reference = root.join(name).join("reference.json");
        // T154: a multi-part task resolves each part through its own oracle link.
        if let Some(parts) = cad_evals::load_parts(&reference).unwrap() {
            for (part, m) in parts {
                let source = root
                    .join("../../evals/parts")
                    .join(format!("snapfit_{part}"))
                    .join("expected.json");
                let v: Value = serde_json::from_slice(&fs::read(source).unwrap()).unwrap();
                assert_eq!(m.volume, v["volume"].as_f64().unwrap(), "{name} {part}");
                assert_eq!(serde_json::json!(m.face_types), v["face_types"]);
            }
            continue;
        }
        let m = cad_evals::load_reference(&reference).unwrap();
        // T009 analytic primitives or independent build123d output by part name.
        let source = match name {
            "stock" | "pin" => root.join(name).join("reference.json"),
            // T155: no cadai golden model of a thread yet, so the oracle lives with the task.
            "hose_adapter_m24" => root.join(name).join("expected.json"),
            _ => root
                .join("../../evals/parts")
                .join(name)
                .join("expected.json"),
        };
        let v: Value = serde_json::from_slice(&fs::read(source).unwrap()).unwrap();
        assert_eq!(m.volume, v["volume"].as_f64().unwrap());
        assert_eq!(
            m.bbox.min,
            serde_json::from_value::<[f64; 3]>(v["bbox"]["min"].clone()).unwrap()
        );
        assert_eq!(
            m.bbox.max,
            serde_json::from_value::<[f64; 3]>(v["bbox"]["max"].clone()).unwrap()
        );
        assert_eq!(serde_json::json!(m.face_types), v["face_types"]);
    }
}

#[test]
fn missing_volume_reports_source() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/no-volume.json");
    let err = cad_evals::load_reference(&path).err().unwrap();
    assert!(err.contains("no-volume.json") && err.contains("volume"));
}

use serde_json::Value;

#[test]
fn malformed_reference_names_field() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    // A zero-width enclosing box has zero volume.
    for (file, field) in [("empty.json", "volume"), ("flat.json", "bbox")] {
        let error = cad_evals::load_reference(&root.join(file)).err().unwrap();
        assert!(error.contains(file) && error.contains(field), "{error}");
    }
}
use std::{collections::HashSet, fs, path::Path};

#[test]
fn benchmark_progression_and_primitive_formulas() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bench/tasks");
    // Increasing construction demands, with arbitrary order within a tier.
    let tiers = [
        "stock pin",
        "chamfered_block plate_with_holes rounded_block filleted_plate flanged_bushing",
        "shelled_box slot_plate l_bracket pipe_elbow stepped_shaft",
        "face_sketch_block hole_plate l_bracket_countersunk snapfit_box hose_adapter_m24",
        "speaker-wall-mount",
    ];
    let mut last = 0;
    for name in fs::read_to_string(root.join("order.txt")).unwrap().lines() {
        let tier = tiers
            .iter()
            .position(|group| group.split_whitespace().any(|part| part == name))
            .unwrap();
        assert!(tier >= last, "{name}");
        last = tier;
        if name == "speaker-wall-mount" {
            continue;
        }
        let dir = root.join(name);
        let prompt = fs::read_to_string(dir.join("prompt.md")).unwrap();
        let numbers = prompt
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty());
        assert!(prompt.contains("mm") && numbers.count() >= 2, "{name}");
        let r: Value =
            serde_json::from_slice(&fs::read(dir.join("reference.json")).unwrap()).unwrap();
        if name == "snapfit_box" {
            let parts: Vec<_> = r["parts"].as_array().unwrap().iter().collect();
            assert_eq!(parts.len(), 2);
            for (part, file) in parts.iter().zip(["box", "lid"]) {
                assert_eq!(part["name"], file);
                assert_eq!(
                    part["oracle"],
                    format!("../../../evals/parts/snapfit_{file}/expected.json")
                );
            }
            continue;
        }
        if name == "hose_adapter_m24" {
            assert_eq!(r["oracle"], "expected.json");
            continue;
        }
        if tier != 0 {
            assert_eq!(
                r["oracle"],
                format!("../../../evals/parts/{name}/expected.json")
            );
            continue;
        }
        assert!(!r["provenance"].as_str().unwrap().trim().is_empty());
        // Rectangular stock and radius-5 cylinder from the dimensioned prompts.
        let (volume, min, max, faces) = match name {
            "stock" => (
                30.0 * 20.0 * 10.0,
                [0, 0, 0],
                [30, 20, 10],
                serde_json::json!({"PLANE":6}),
            ),
            "pin" => (
                std::f64::consts::PI * 25.0 * 20.0,
                [-5, -5, 0],
                [5, 5, 20],
                serde_json::json!({"PLANE":2,"CYLINDER":1}),
            ),
            _ => unreachable!(),
        };
        assert!((r["volume"].as_f64().unwrap() - volume).abs() < 1e-10);
        assert_eq!(r["bbox"], serde_json::json!({"min":min,"max":max}));
        assert_eq!(r["face_types"], faces);
    }
}

#[test]
fn dimensioned_benchmark_with_independent_references() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bench/tasks");
    let order = fs::read_to_string(root.join("order.txt")).expect("benchmark difficulty order");
    let names: Vec<_> = order.lines().collect();
    assert!(names.len() >= 15);
    assert_eq!(names.iter().collect::<HashSet<_>>().len(), names.len());
    assert_eq!(names.last(), Some(&"speaker-wall-mount"));
    for name in names {
        let dir = root.join(name);
        let prompt = fs::read_to_string(dir.join("prompt.md")).unwrap();
        assert!(prompt.contains(|c: char| c.is_ascii_digit()), "{name}");
        let read = |path| serde_json::from_slice::<Value>(&fs::read(path).unwrap()).unwrap();
        let reference = read(dir.join("reference.json"));
        if name == "speaker-wall-mount" {
            assert!(reference["checks"]["volume_cm3"].is_object());
            continue;
        }
        // T154: each part of a multi-part task links to its own oracle measurement.
        if let Some(parts) = reference["parts"].as_array() {
            for part in parts {
                let file = dir.join(part["oracle"].as_str().unwrap());
                assert!(file.with_file_name("oracle.py").is_file(), "{name}");
                let metrics = read(file);
                assert!(metrics["volume"].as_f64().unwrap() > 0.0);
            }
            continue;
        }
        // T004 build123d measurements or closed-form primitives.
        let metrics = if let Some(path) = reference["oracle"].as_str() {
            let file = dir.join(path);
            assert!(file.with_file_name("oracle.py").is_file());
            assert_eq!(file.parent().unwrap().file_name().unwrap(), name);
            read(file)
        } else {
            assert!(reference["provenance"].is_string());
            reference
        };
        assert!(metrics["volume"].as_f64().unwrap() > 0.0);
        assert!(!metrics["face_types"].as_object().unwrap().is_empty());
        for key in ["min", "max"] {
            let xyz = metrics["bbox"][key].as_array().unwrap();
            assert_eq!(xyz.len(), 3);
            assert!(xyz.iter().all(Value::is_number));
        }
    }
}
