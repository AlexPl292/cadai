use cad_evals::mania_inputs::publish;
use cad_evals::mania_inputs::score_session;

#[test]
fn paired_publication() {
    let (mut year, mut report) = fixture();
    year["status"] = json!("complete");
    let manifest = json!({"years":[year]});
    report["tokens"] = json!(42);
    report["turns"] = json!(2);
    let sessions = |r: &Value| {
        Sessions::from([(
            2025,
            (serde_json::to_vec(r).unwrap(), std::time::Duration::ZERO),
        )])
    };
    let cad = sessions(&report);
    // Both masses are at the inclusive limits. Invalid baseline phase one fails.
    report["phase1"]["valid"] = json!(false);
    let baseline = sessions(&report);
    let dir = std::env::temp_dir().join(format!("paired-mania-{}", std::process::id()));
    let path = dir.join("modelmania-2026-12-17.json");
    let write = |b| publish(&dir, "2026-12-17", &manifest, &cad, b);
    let empty = Sessions::new();
    assert!(write(&empty).unwrap_err().contains("2025"));
    assert!(!path.exists());
    write(&baseline).unwrap();
    assert!(write(&cad)
        .unwrap_err()
        .contains("modelmania-2026-12-17.json"));
    let result: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(result["cadai"]["summary"], "phase1 1/1, phase2 1/1");
    assert_eq!(result["build123d"]["summary"], "phase1 0/1, phase2 1/1");
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}
use cad_evals::mania_inputs::{summarize, Sessions};

#[test]
fn distinct_phase_totals() {
    let (mut year, mut report) = fixture();
    year["status"] = json!("complete");
    report["tokens"] = json!(20);
    report["turns"] = json!(1);
    // 101 exceeds 100 * 1.005 while 202 equals 200 * 1.01.
    report["phase1"]["mass_g"] = json!(101);
    let sessions = Sessions::from([(
        2025,
        (report.to_string().into_bytes(), std::time::Duration::ZERO),
    )]);
    let result = summarize(&json!({"years":[year]}), &sessions).unwrap();
    assert_eq!(result["summary"], "phase1 0/1, phase2 1/1");
}

#[test]
fn aggregate_sessions() {
    let (mut year, mut report) = fixture();
    year["status"] = json!("complete");
    report["tokens"] = json!(42);
    report["turns"] = json!(3);
    let mut sessions = Sessions::new();
    sessions.insert(
        2025,
        (
            report.to_string().into_bytes(),
            std::time::Duration::from_millis(75),
        ),
    );
    let mut other = year.clone();
    other["year"] = json!(2024);
    // Invalid phase 1 and 203 > 200 * 1.01. Only 2025 passes either phase.
    report["phase1"]["valid"] = json!(false);
    report["phase2"]["mass_g"] = json!(203);
    sessions.insert(
        2024,
        (report.to_string().into_bytes(), std::time::Duration::ZERO),
    );
    let result = summarize(
        &json!({"years":[year,other,{"status":"partial"}]}),
        &sessions,
    )
    .unwrap();
    assert_eq!(result["summary"], "phase1 1/2, phase2 1/2");
    assert_eq!(result["years"]["2024"]["report"], report);
    assert_eq!(result["years"]["2024"]["passed"], json!([false, false]));
    assert_eq!(result["years"]["2025"]["wall_ms"], 75);
    assert_eq!(result["years"]["2025"]["passed"], json!([true, true]));
}

#[test]
fn reject_incomplete_runs() {
    let (mut year, mut report) = fixture();
    year["status"] = json!("complete");
    let manifest = json!({"years":[year]});
    let mut sessions = Sessions::new();
    assert!(summarize(&manifest, &sessions)
        .unwrap_err()
        .contains("2025"));
    report["tokens"] = json!(12);
    for (data, field) in [(vec![], "JSON"), (report.to_string().into_bytes(), "turns")] {
        sessions.insert(2025, (data, std::time::Duration::ZERO));
        let error = summarize(&manifest, &sessions).unwrap_err();
        assert!(error.contains("2025") && error.contains(field));
    }
    assert!(summarize(&json!({"years":[]}), &sessions)
        .unwrap_err()
        .contains("2025"));
}
use serde_json::{json, Value};

fn fixture() -> (Value, Value) {
    // Synthetic 100 g reference gives a default upper bound of 100.5 g.
    let mass = json!({"quantity":"mass","unit":"g","value":100});
    let year = json!({"year":2025,"answers":{
        "phase1":[{"quantity":"volume","unit":"mm^3","value":900},mass],
        "phase2":[{"quantity":"mass","unit":"g","value":200,"tolerance":0.01}]
    }});
    let report = json!({"phase1":{"valid":true,"mass_g":100.5},
                        "phase2":{"valid":true,"mass_g":202}});
    (year, report)
}

#[test]
fn independent_scores() {
    let (year, mut report) = fixture();
    // 200 * 1.01 = 202 g inclusive.
    assert_eq!(score_session(&year, &report).unwrap(), [true, true]);
    report["phase1"]["mass_g"] = json!(101);
    assert_eq!(score_session(&year, &report).unwrap(), [false, true]);
    report["phase2"]["valid"] = json!(false);
    assert_eq!(score_session(&year, &report).unwrap(), [false, false]);
}

#[test]
fn contextual_errors() {
    let (mut year, mut report) = fixture();
    report["phase2"]["mass_g"] = json!(-1);
    let error = score_session(&year, &report).unwrap_err();
    assert!(error.contains("2025") && error.contains("phase2"));
    year["answers"]["phase1"][1]["unit"] = json!("kg");
    let error = score_session(&year, &fixture().1).unwrap_err();
    assert!(error.contains("2025") && error.contains("phase1"));
}

#[test]
fn scored_phases_follow_readiness() {
    // T049: a partial year scores only its `benchmark_ready` phases; without any, it does not run.
    use cad_evals::mania_inputs::{runnable, score_year};
    let (mut year, mut report) = fixture();
    year["status"] = json!("partial");
    assert!(!runnable(&year));
    year["benchmark_ready"] = json!({"phase1": false, "phase2": true});
    assert!(runnable(&year));
    // Phase 1 is unscored, so its missing measurement is not read.
    report["phase1"] = Value::Null;
    assert_eq!(score_year(&year, &report).unwrap(), [None, Some(true)]);
    year["benchmark_ready"] = json!({"phase1": true, "phase2": false});
    report["phase1"] = json!({"valid": true, "mass_g": 101});
    report["phase2"] = Value::Null;
    assert_eq!(score_year(&year, &report).unwrap(), [Some(false), None]);
}
