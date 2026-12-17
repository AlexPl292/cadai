use cad_evals::mania_inputs::prepare;
use serde_json::json;
use std::{fs, path::PathBuf};

fn fixture(name: &str, file: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("mania-{name}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    fs::create_dir(root.join("2026")).unwrap();
    fs::create_dir_all(root.join("data/2026")).unwrap();
    fs::write(root.join("2026/task.md"), "prompt").unwrap();
    fs::write(root.join("data/2026/a.pdf"), [255]).unwrap();
    fs::write(root.join("data/2026/b.pdf"), [42]).unwrap();
    fs::write(root.join("data/2026/key"), "secret").unwrap();
    let manifest = json!({"years":[{"year":2025,"status":"partial"},
        {"year":2026,"status":"complete","answers":"secret",
        "sources":{"drawings":[{"file":"a.pdf"},{"file":file}]}}]});
    fs::write(root.join("manifest.json"), manifest.to_string()).unwrap();
    root
}

#[test]
fn only_declared_inputs() {
    // Exact bytes and paths from the synthetic dataset above.
    let root = fixture("good", "b.pdf");
    let bundles = prepare(&root).unwrap();
    fs::remove_dir_all(root).unwrap();
    assert_eq!(bundles.len(), 1);
    let files = &bundles[&2026];
    assert_eq!(files.len(), 3);
    for (path, bytes) in [
        ("task.md", b"prompt".as_slice()),
        ("data/2026/a.pdf", &[255]),
        ("data/2026/b.pdf", &[42]),
    ] {
        assert_eq!(
            files[&PathBuf::from(format!("bench/modelmania/{path}"))],
            bytes
        );
    }
}

#[test]
fn separate_complete_years() {
    let root = fixture("two", "b.pdf");
    let path = root.join("manifest.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let mut second = manifest["years"][1].clone();
    second["year"] = json!(2027);
    manifest["years"].as_array_mut().unwrap().push(second);
    fs::write(path, manifest.to_string()).unwrap();
    fs::create_dir(root.join("2027")).unwrap();
    fs::write(root.join("2027/task.md"), "second").unwrap();
    fs::create_dir(root.join("data/2027")).unwrap();
    for file in ["a.pdf", "b.pdf"] {
        fs::write(root.join("data/2027").join(file), [9]).unwrap();
    }
    let bundles = prepare(&root).unwrap();
    fs::remove_dir_all(root).unwrap();
    // Each synthetic prompt belongs to its own year.
    let task = PathBuf::from("bench/modelmania/task.md");
    assert_eq!(bundles[&2026][&task], b"prompt");
    assert_eq!(bundles[&2027][&task], b"second");
}

#[test]
fn bad_drawings() {
    for (name, file, reason) in [
        ("missing", "missing.pdf", "missing.pdf"),
        ("escape", "../key", "unsafe"),
    ] {
        let root = fixture(name, file);
        let error = prepare(&root).unwrap_err();
        fs::remove_dir_all(root).unwrap();
        assert!(error.contains("2026") && error.contains(reason), "{error}");
    }
}
