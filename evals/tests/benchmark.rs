use serde_json::Value;
use std::{collections::HashSet, fs, path::Path};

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
