use cad_evals::mania_inputs::score_session;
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
