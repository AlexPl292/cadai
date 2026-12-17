use cad_evals::{benchmark_jobs, load_reference, session_report};
use serde_json::json;
use std::path::Path;

const ROOT: &str = "../bench/tasks";
const EVENTS: &str = r#"{"type":"turn.started"}
{"type":"turn.completed","usage":{"input_tokens":17,"output_tokens":4}}"#;

#[test]
fn reports_pair() {
    let root = Path::new(ROOT);
    // Stock reference: 30 × 20 × 10 box with six planes. Perturb volume only.
    let mut part = load_reference(&root.join("stock/reference.json")).unwrap();
    part.volume = 5990.;
    let jobs = benchmark_jobs(root).unwrap();
    for (job, backend) in jobs.iter().zip(["cadai", "build123d"]) {
        assert_eq!(
            session_report(root, job, EVENTS, false, &part).unwrap(),
            json!({"task":"stock","backend":backend,"valid":false,"volume":false,
                "bbox":true,"face_types":true,"turns":1,"input_tokens":17,"output_tokens":4})
        );
    }
}

#[test]
fn pin_reference() {
    let root = Path::new(ROOT);
    let job = &benchmark_jobs(root).unwrap()[2];
    // Pin: radius 5, height 20. Preserve πr²h and the surfaces, shift one bound.
    let mut part = load_reference(&root.join("pin/reference.json")).unwrap();
    part.bbox.max[2] = 21.;
    assert_eq!(
        session_report(root, job, EVENTS, false, &part).unwrap(),
        json!({"task":"pin","backend":"cadai","valid":false,"volume":true,
            "bbox":false,"face_types":true,"turns":1,"input_tokens":17,"output_tokens":4})
    );
}

#[test]
fn contextual_errors() {
    let root = Path::new(ROOT);
    let job = &benchmark_jobs(root).unwrap()[1];
    let mut part = load_reference(&root.join("stock/reference.json")).unwrap();
    let usage = session_report(root, job, "", true, &part);
    let reference = session_report(Path::new("missing"), job, EVENTS, true, &part);
    part.volume = 0.;
    let measurement = session_report(root, job, EVENTS, true, &part);
    for result in [usage, reference, measurement] {
        let error = result.unwrap_err();
        assert!(error.contains("stock") && error.contains("build123d"));
    }
}
