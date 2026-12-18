//! T120: the ModelMania scorer reads volume answers, alternative values and answer tiers.
//! All values here are synthetic; the comments give the tolerance arithmetic.

use cad_evals::mania_inputs::{score_session, summarize, Sessions};
use serde_json::{json, Value};

fn sessions(report: &Value) -> Sessions {
    Sessions::from([(
        2005,
        (report.to_string().into_bytes(), std::time::Duration::ZERO),
    )])
}

/// A year without material: both phases have only a volume answer.
fn volume_year() -> Value {
    json!({"year": 2005, "status": "partial",
    "benchmark_ready": {"phase1": true, "phase2": true},
    "units": {"length": "mm", "mass": null}, "material": null,
    "answers": {
        "phase1": [{"quantity": "volume", "unit": "mm^3", "value": 1000, "tier": "community"}],
        "phase2": [{"quantity": "volume", "unit": "mm^3", "value": 2000}]
    }})
}

#[test]
fn volume_answer_scores_the_volume() {
    let year = volume_year();
    // 1000 * 1.005 = 1005 inclusive; 2000 * 1.005 = 2010 < 2011. No mass in the report.
    let report = json!({
        "phase1": {"valid": true, "mass_g": null, "volume_mm3": 1005},
        "phase2": {"valid": true, "mass_g": null, "volume_mm3": 2011}
    });
    assert_eq!(score_session(&year, &report).unwrap(), [true, false]);
    // An invalid solid fails even at the exact volume; a failed session has no volume.
    let report = json!({
        "phase1": {"valid": false, "mass_g": null, "volume_mm3": 1000},
        "phase2": {"valid": false, "mass_g": null, "volume_mm3": null}
    });
    assert_eq!(score_session(&year, &report).unwrap(), [false, false]);
}

#[test]
fn mass_answer_wins_when_the_year_has_both() {
    // Official years list mass and volume; the mass decides. 100 g ± 0.5 %, 900 mm³ is far off.
    let year = json!({"year": 2005,
    "material": {"name": "t", "density": {"value": 1000, "unit": "kg/m^3"}},
    "units": {"length": "mm", "mass": "g"},
    "answers": {
        "phase1": [{"quantity": "volume", "unit": "mm^3", "value": 900},
                   {"quantity": "mass", "unit": "g", "value": 100}],
        "phase2": [{"quantity": "mass", "unit": "g", "value": 100}]
    }});
    let report = json!({
        "phase1": {"valid": true, "mass_g": 100, "volume_mm3": 100000},
        "phase2": {"valid": true, "mass_g": 100, "volume_mm3": 100000}
    });
    assert_eq!(score_session(&year, &report).unwrap(), [true, true]);
}

#[test]
fn alternative_values_pass_on_either() {
    // Two sources: 1000 and 1010 mm³. 1013 is within 0.5 % of 1010 (1015.05) only;
    // 996 is within 0.5 % of 1000 (995) only; 1020 is outside both (1015.05).
    let mut year = volume_year();
    year["answers"]["phase1"][0]["alt_values"] = json!([1010]);
    let row = |v: f64| {
        json!({
            "phase1": {"valid": true, "mass_g": null, "volume_mm3": v},
            "phase2": {"valid": true, "mass_g": null, "volume_mm3": 2000}
        })
    };
    for (volume, pass) in [(1013.0, true), (996.0, true), (1020.0, false)] {
        assert_eq!(
            score_session(&year, &row(volume)).unwrap()[0],
            pass,
            "{volume}"
        );
    }
}

#[test]
fn malformed_alternative_values_are_errors() {
    let mut year = volume_year();
    year["answers"]["phase1"][0]["alt_values"] = json!(["big"]);
    let report = json!({
        "phase1": {"valid": true, "mass_g": null, "volume_mm3": 1000},
        "phase2": {"valid": true, "mass_g": null, "volume_mm3": 2000}
    });
    let error = score_session(&year, &report).unwrap_err();
    assert!(
        error.contains("2005") && error.contains("phase1") && error.contains("alt_values"),
        "{error}"
    );
}

#[test]
fn missing_answer_names_mass_and_volume() {
    let mut year = volume_year();
    year["answers"]["phase2"] = json!([{"quantity": "volume", "unit": "cm^3", "value": 2}]);
    let report = json!({
        "phase1": {"valid": true, "mass_g": null, "volume_mm3": 1000},
        "phase2": {"valid": true, "mass_g": null, "volume_mm3": 2000}
    });
    let error = score_session(&year, &report).unwrap_err();
    assert!(
        error.contains("phase2") && error.contains("mass") && error.contains("volume"),
        "{error}"
    );
}

#[test]
fn rows_and_summary_report_the_tier() {
    // Phase 1 is community (passes), phase 2 is official by default (fails: 2011 > 2010).
    let mut report = json!({
        "phase1": {"valid": true, "mass_g": null, "volume_mm3": 1000},
        "phase2": {"valid": true, "mass_g": null, "volume_mm3": 2011}
    });
    report["turns"] = json!(1);
    report["tokens"] = json!(10);
    let result = summarize(&json!({"years": [volume_year()]}), &sessions(&report)).unwrap();
    let row = &result["years"]["2005"];
    assert_eq!(row["passed"], json!([true, false]));
    assert_eq!(row["tier"], json!(["community", "official"]));
    assert_eq!(result["summary"], "phase1 1/1, phase2 0/1");
    assert_eq!(
        result["summary_by_tier"],
        json!({"official": "phase1 0/0, phase2 0/1", "community": "phase1 1/1, phase2 0/0"})
    );
}

#[test]
fn unscored_phase_has_no_tier() {
    let mut year = volume_year();
    year["benchmark_ready"]["phase2"] = json!(false);
    let report = json!({
        "phase1": {"valid": true, "mass_g": null, "volume_mm3": 1000},
        "phase2": null, "turns": 1, "tokens": 10
    });
    let result = summarize(&json!({"years": [year]}), &sessions(&report)).unwrap();
    assert_eq!(result["years"]["2005"]["tier"], json!(["community", null]));
}

#[test]
fn unknown_tier_is_an_error() {
    let mut year = volume_year();
    year["answers"]["phase1"][0]["tier"] = json!("forum");
    let report = json!({
        "phase1": {"valid": true, "mass_g": null, "volume_mm3": 1000},
        "phase2": {"valid": true, "mass_g": null, "volume_mm3": 2000},
        "turns": 1, "tokens": 10
    });
    let error = summarize(&json!({"years": [year]}), &sessions(&report)).unwrap_err();
    assert!(error.contains("2005") && error.contains("tier"), "{error}");
}
