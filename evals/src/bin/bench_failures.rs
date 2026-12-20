use serde_json::Value;

fn failures(rows: &[Value]) -> Result<String, String> {
    let mut output = String::new();
    for (index, row) in rows.iter().enumerate() {
        let task = row["task"]
            .as_str()
            .ok_or_else(|| format!("report {}: check task name", index + 1))?;
        match row["backend"].as_str() {
            // Only cadai failures are triaged; the competitor backends are the baseline.
            Some("build123d" | "text-to-cad") => continue,
            Some("cadai") if task == "speaker-wall-mount" => continue,
            Some("cadai") => {}
            _ => return Err(format!("{task}: expected cadai or build123d backend")),
        }
        let mut passed = true;
        for flag in ["valid", "volume", "bbox", "face_types"] {
            passed &= row[flag]
                .as_bool()
                .ok_or_else(|| format!("{task}: expected boolean {flag} score"))?;
        }
        if !passed {
            output.push_str(task);
            output.push('\n');
        }
    }
    Ok(output)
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
fn other_backend_rows_do_not_stop_the_triage() {
    // T160 review: a run with text-to-cad rows still lists the cadai failures.
    use serde_json::json;
    let rows = [
        json!({"backend":"cadai","task":"box","valid":true,"volume":false,"bbox":true,"face_types":true}),
        json!({"backend":"text-to-cad","task":"box","valid":false,"volume":false,"bbox":false,"face_types":false}),
    ];
    assert_eq!(failures(&rows).unwrap(), "box\n");
}

#[test]
fn missing_score() {
    let row = serde_json::json!({"backend":"cadai","task":"box","valid":false});
    assert!(failures(&[row]).unwrap_err().contains("box"));
}
