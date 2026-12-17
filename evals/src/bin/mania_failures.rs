use serde_json::Value;

fn failures(run: &Value) -> Result<String, String> {
    let years = run["cadai"]["years"]
        .as_object()
        .ok_or("check cadai.years in the paired result")?;
    let mut output = String::new();
    for (year, row) in years {
        // `null` is a phase without an official answer: not scored, not a failure.
        let passed: [Option<bool>; 2] = serde_json::from_value(row["passed"].clone())
            .map_err(|e| format!("{year}: check passed flags: {e}"))?;
        let failed: Vec<&str> = ["phase1", "phase2"]
            .into_iter()
            .zip(passed)
            .filter(|(_, pass)| *pass == Some(false))
            .map(|(phase, _)| phase)
            .collect();
        if !failed.is_empty() {
            output.push_str(&format!("{year} {}\n", failed.join(" ")));
        }
    }
    Ok(output)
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
fn unscored_phases_are_not_failures() {
    // T049: `null` marks a phase without an official answer.
    let run = serde_json::json!({"cadai":{"years":{
        "2009":{"passed":[true,null]}, "2010":{"passed":[false,null]},
        "2011":{"passed":[null,false]}
    }}});
    assert_eq!(failures(&run).unwrap(), "2010 phase1\n2011 phase2\n");
}

#[test]
fn malformed_flags() {
    let run = serde_json::json!({"cadai":{"years":{"2026":{"passed":[false,1]}}}});
    assert!(failures(&run).unwrap_err().contains("2026"));
}
