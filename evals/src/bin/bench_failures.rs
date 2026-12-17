use serde_json::Value;

fn failures(_rows: &[Value]) -> Result<String, String> {
    todo!()
}

fn main() -> Result<(), String> {
    let path = std::env::args().nth(1).ok_or("supply a T041 result path")?;
    let bytes = std::fs::read(&path).map_err(|e| format!("{path}: {e}"))?;
    let rows: Vec<Value> = serde_json::from_slice(&bytes).map_err(|e| format!("{path}: {e}"))?;
    print!("{}", failures(&rows)?);
    Ok(())
}

#[test]
fn triage() {
    use serde_json::json;
    // T038 requires all four flags. Each synthetic failure violates exactly one.
    let good = json!({"backend":"cadai","task":"ok","valid":true,"volume":true,"bbox":true,"face_types":true});
    let mut rows = vec![
        good.clone(),
        json!({"backend":"cadai","task":"speaker-wall-mount"}),
    ];
    for flag in ["valid", "volume", "bbox", "face_types"] {
        let mut row = good.clone();
        row["task"] = json!(flag);
        row[flag] = json!(false);
        rows.push(row.clone());
        row["backend"] = json!("build123d");
        rows.push(row);
    }
    assert_eq!(
        failures(&rows).unwrap(),
        "valid\nvolume\nbbox\nface_types\n"
    );
}

#[test]
fn missing_score() {
    let row = serde_json::json!({"backend":"cadai","task":"box","valid":false});
    assert!(failures(&[row]).unwrap_err().contains("box"));
}
