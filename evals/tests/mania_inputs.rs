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
