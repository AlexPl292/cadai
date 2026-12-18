//! T120 review: a volume answer in mm³ on a year drawn in inches is not scored silently.
//! The fake agent writes a 10 mm cube (1000 mm³); the answer equals it, so only the unit
//! check can make the phase fail.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

const DATE: &str = "2099-01-03";

fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

fn fixture() -> PathBuf {
    let root = std::env::temp_dir().join(format!("cadai-bench-units-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write("bench/tasks/order.txt", "");
    let year = json!({
        "year": 2099, "status": "partial",
        "benchmark_ready": {"phase1": true, "phase2": false},
        "units": {"length": "in", "mass": null},
        "material": null,
        "sources": {"drawings": [{"phase": "both", "file": "drawing.pdf"}]},
        "answers": {
            "phase1": [{"quantity": "volume", "value": 1000, "unit": "mm^3",
                        "tier": "community", "provenance": "community"}],
            "phase2": []
        }
    });
    write(
        "bench/modelmania/manifest.json",
        &json!({ "years": [year] }).to_string(),
    );
    write("bench/modelmania/2099/task.md", "Phase 1: a 10 mm cube.\n");
    write("bench/modelmania/data/2099/drawing.pdf", "%PDF-fake\n");
    write(
        "measure.sh",
        "#!/bin/sh\nsed -n 's/^# measure: //p' \"$1\"\n",
    );
    Command::new("chmod")
        .args(["+x", root.join("measure.sh").to_str().unwrap()])
        .status()
        .unwrap();
    git(&root, &["init", "-q"]);
    git(&root, &["config", "user.email", "bench@example.com"]);
    git(&root, &["config", "user.name", "bench"]);
    git(&root, &["config", "commit.gpgsign", "false"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    root
}

#[test]
fn inch_year_volume_answer_reports_the_unit() {
    let root = fixture();
    let out = Command::new("../scripts/bench.sh")
        .args(["--suite", "modelmania"])
        .env("BENCH_ROOT", &root)
        .env("BENCH_BIN", env!("CARGO_BIN_EXE_bench_run"))
        .env("BENCH_AGENT", "fake")
        .env("BENCH_DATE", DATE)
        .env("BENCH_MEASURE", root.join("measure.sh"))
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let path = root.join(format!("bench/results/modelmania-{DATE}.json"));
    let mania: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    for backend in ["cadai", "build123d"] {
        let year = &mania[backend]["years"]["2099"];
        assert_eq!(year["passed"], json!([false, null]), "{backend}: {year}");
        let error = year["report"]["error"].as_str().unwrap_or_default();
        assert!(error.contains("mm"), "{backend}: {year}");
    }
    fs::remove_dir_all(root).unwrap();
}
