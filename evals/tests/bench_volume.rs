//! T120: `scripts/bench.sh` scores a ModelMania year without material by its volume answer.
//! The fake agent writes a 10 mm cube (1000 mm³) for Phase 1 and 10 × 10 × 20 (2000 mm³)
//! for Phase 2; the answers are those analytic volumes.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

const DATE: &str = "2099-01-02";

fn git(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(root)
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

fn fixture() -> PathBuf {
    let root = std::env::temp_dir().join(format!("cadai-bench-volume-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write("bench/tasks/order.txt", "");
    let year = json!({
        "year": 2099, "status": "partial",
        "benchmark_ready": {"phase1": true, "phase2": true},
        "units": {"length": "mm", "mass": null},
        "material": null,
        "sources": {"drawings": [{"phase": "both", "file": "drawing.pdf"}]},
        "answers": {
            "phase1": [{"quantity": "volume", "value": 1000, "unit": "mm^3",
                        "tier": "community", "provenance": "community"}],
            "phase2": [{"quantity": "volume", "value": 2000, "unit": "mm^3",
                        "tier": "community", "provenance": "community"}]
        }
    });
    write(
        "bench/modelmania/manifest.json",
        &json!({ "years": [year] }).to_string(),
    );
    write(
        "bench/modelmania/2099/task.md",
        "Phase 1: a 10 mm cube. Phase 2: make it 20 mm tall.\n",
    );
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
fn year_without_material_scores_its_volume() {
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
        let side = &mania[backend];
        let year = &side["years"]["2099"];
        assert_eq!(year["passed"], json!([true, true]), "{backend}: {year}");
        assert_eq!(year["tier"], json!(["community", "community"]));
        let report = &year["report"];
        assert!(report["error"].is_null(), "{backend}: {report}");
        for (phase, volume) in [("phase1", 1000.0), ("phase2", 2000.0)] {
            let measured = report[phase]["volume_mm3"].as_f64().unwrap();
            assert!((measured - volume).abs() < 1e-6, "{backend} {phase}");
            assert!(report[phase]["mass_g"].is_null(), "{backend} {phase}");
        }
        assert_eq!(
            side["summary_by_tier"]["community"],
            "phase1 1/1, phase2 1/1"
        );
    }
    fs::remove_dir_all(root).unwrap();
}
