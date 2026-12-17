use cad_evals::mania_inputs::prepare;
use cad_evals::mania_inputs::run_sessions;
use serde_json::json;
use std::process::Command;

#[test]
fn capture_redirected_streams_under_scratch() {
    use std::process::Stdio;
    let root = fixture("streams", "b.pdf");
    let scratch = root.join("scratch");
    fs::create_dir(&scratch).unwrap();
    let mut cmd = Command::new("sh");
    cmd.stdout(Stdio::null())
        .stderr(Stdio::null())
        .args(["-c", "cd ..; pwd -P; echo diagnostic >&2; exit \"$CODE\""]);
    cmd.env("CODE", "1");
    let error = run_sessions(&root, &scratch, &mut cmd).unwrap_err();
    cmd.env("CODE", "0");
    let results = run_sessions(&root, &scratch, &mut cmd).unwrap();
    let expected = format!("{}\n", scratch.canonicalize().unwrap().display());
    fs::remove_dir_all(root).unwrap();
    assert_eq!(results[&2026].0, expected.as_bytes());
    assert!(error.contains("diagnostic"));
}

#[test]
fn fresh_sessions() {
    let root = fixture("sessions", "b.pdf");
    let scratch = root.join("scratch");
    fs::create_dir(&scratch).unwrap();
    // Two copies of the fixture with distinct prompts.
    fs::create_dir(root.join("2025")).unwrap();
    fs::write(root.join("2025/task.md"), "older").unwrap();
    fs::create_dir(root.join("data/2025")).unwrap();
    fs::write(root.join("data/2025/a.pdf"), [1]).unwrap();
    let manifest = json!({"years":([2025,2026].map(|year| json!({
        "year":year,"status":"complete","sources":{"drawings":[{"file":"a.pdf"}]}
    }))) });
    fs::write(root.join("manifest.json"), manifest.to_string()).unwrap();
    let mut cmd = Command::new("sh");
    cmd.args(["-ec", "test ! -e marker; touch marker; test $(find . -type f | wc -l) -eq 3; cat bench/modelmania/task.md bench/modelmania/data/*/a.pdf"]);
    let results = run_sessions(&root, &scratch, &mut cmd).unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[&2025].0, b"older\x01");
    assert_eq!(results[&2026].0, b"prompt\xff");
    assert!(results.values().all(|(_, elapsed)| !elapsed.is_zero()));
    assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn failed_session() {
    let root = fixture("failed", "b.pdf");
    let scratch = root.join("scratch");
    fs::create_dir(&scratch).unwrap();
    let mut cmd = Command::new("sh");
    cmd.args(["-c", "echo broken >&2; exit 3"]);
    let error = run_sessions(&root, &scratch, &mut cmd).unwrap_err();
    assert!(error.contains("2026") && error.contains("broken"));
    assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0);
    fs::remove_dir_all(root).unwrap();
}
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
