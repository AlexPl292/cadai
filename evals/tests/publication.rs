use cad_evals::publish_reports;
use serde_json::{json, Value};
use std::{fs, path::Path};

#[test]
fn paired_publication() {
    let root = Path::new("../bench/tasks");
    let dir = std::env::temp_dir().join(format!("cadai-pairs-{}", std::process::id()));
    let file = dir.join("2026-12-17.json");
    // T032 specifies corpus order and cadai first. Synthetic usage distinguishes rows.
    let mut rows = Vec::new();
    for task in include_str!("../../bench/tasks/order.txt").lines() {
        for backend in ["cadai", "build123d"] {
            rows.push(json!({"task":task,"backend":backend,"turns":rows.len()}));
        }
    }
    let save = |data: &[Value]| publish_reports(root, &dir, "2026-12-17", data);
    assert!(save(&rows[1..]).is_err());
    rows.push(rows[0].clone());
    assert!(save(&rows).is_err());
    rows.pop();
    for index in [1, 2] {
        rows.swap(0, index);
        assert!(save(&rows).is_err());
        rows.swap(0, index);
    }
    for date in ["sub/day", "sub\\day"] {
        assert!(publish_reports(root, &dir, date, &rows).is_err());
    }
    assert!(!file.exists());
    save(&rows).unwrap();
    let original = fs::read(&file).unwrap();
    assert_eq!(
        serde_json::from_slice::<Vec<Value>>(&original).unwrap(),
        rows
    );
    rows[0]["turns"] = json!(99);
    assert!(save(&rows).is_err());
    assert_eq!(fs::read(&file).unwrap(), original);
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
}
