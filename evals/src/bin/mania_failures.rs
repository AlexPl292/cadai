use serde_json::Value;

fn failures(_run: &Value) -> Result<String, String> {
    todo!()
}

fn main() -> Result<(), String> {
    let path = std::env::args()
        .nth(1)
        .ok_or("supply a ModelMania result path")?;
    let bytes = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
    let run = serde_json::from_slice(&bytes).map_err(|e| format!("{path}: {e}"))?;
    print!("{}", failures(&run)?);
    Ok(())
}

#[test]
fn failed_phases() {
    // T039 orders flags by phase. Only false cadai flags require triage.
    let run = serde_json::json!({
        "cadai":{"years":{
            "2021":{"passed":[false,true]}, "2022":{"passed":[true,false]},
            "2023":{"passed":[false,false]}, "2024":{"passed":[true,true]}
        }},
        "build123d":{"years":{"2024":{"passed":[false,false]}}}
    });
    assert_eq!(
        failures(&run).unwrap(),
        "2021 phase1\n2022 phase2\n2023 phase1 phase2\n"
    );
}

#[test]
fn malformed_flags() {
    let run = serde_json::json!({"cadai":{"years":{"2026":{"passed":[false,1]}}}});
    assert!(failures(&run).unwrap_err().contains("2026"));
}
