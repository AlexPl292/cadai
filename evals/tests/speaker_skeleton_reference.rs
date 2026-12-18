//! T106: the skeleton reference volume of speaker-wall-mount comes from the oracle.
//!
//! Provenance: `oracle/speaker_skeleton.py` builds skeleton A exactly as `prompt.md`
//! (ВЕРСИИ → Скелет) specifies it, in build123d. `cd oracle && uv run measure.py
//! speaker_skeleton.py` gives 67580.43052019655 mm³ (valid, one solid); its mirror B gives the
//! same volume. The analytic estimate below uses only the prompt's numbers.

use std::f64::consts::PI;
use std::fs;
use std::path::Path;

use serde_json::Value;

/// Oracle volume of skeleton A (and B), cm³.
const ORACLE_SKELETON_CM3: f64 = 67.58043052019655;

fn reference() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../bench/tasks/speaker-wall-mount/reference.json");
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn reference_skeleton_is_the_oracle_value() {
    let r = reference();
    let v = &r["checks"]["volume_cm3"];
    let skeleton = v["skeleton"].as_f64().unwrap();
    assert!(
        (skeleton - ORACLE_SKELETON_CM3).abs() < 1e-4,
        "skeleton {skeleton}, oracle {ORACLE_SKELETON_CM3}"
    );
    // Shell and full stay the owner's values.
    assert_eq!(v["shell"].as_f64(), Some(79.6));
    assert_eq!(v["full"].as_f64(), Some(332.0));
    let note = r["skeleton_provenance"].as_str().unwrap_or_default();
    assert!(note.contains("oracle/speaker_skeleton.py"), "{note}");
    assert!(note.contains("67.3"), "{note}");
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

/// Inside the footprint x ∈ [−27, 27], y ∈ [−60, 30] with R6 vertical corners.
fn in_footprint(x: f64, y: f64) -> bool {
    if x.abs() > 27.0 || !(-60.0..=30.0).contains(&y) {
        return false;
    }
    // Corner circle centres: (±21, 24) and (±21, −54).
    let dx = (x.abs() - 21.0).max(0.0);
    let dy = (y - 24.0).max(-54.0 - y).max(0.0);
    dx * dx + dy * dy <= 36.0
}

#[test]
fn oracle_matches_the_analytic_estimate() {
    let n = unit([110.0, -50.0, 146.63]);
    let p = [0.0, 0.0, 75.3];
    let z_top = |x: f64, y: f64| p[2] - (n[0] * x + n[1] * y) / n[2];

    // Plate: vertical prism over the footprint, vertical thickness 3/nz.
    let area = 54.0 * 90.0 - 4.0 * (36.0 - 9.0 * PI);
    let t = 3.0 / n[2];
    let plate = area * t;
    // Posts r 8 from z = 0 to the plate's lower plane; the plane is linear, so the mean height
    // over a disk is its height at the centre.
    let posts: f64 = [(0.0, -35.0), (0.0, 15.0), (-17.0, -10.0), (17.0, -10.0)]
        .iter()
        .map(|&(x, y)| PI * 64.0 * (z_top(x, y) - t))
        .sum();
    // Peg: 1 mm of the D4.2 shank below the 3 mm plate, 3 mm above the face, the cone, the head.
    let peg = PI * 2.1 * 2.1 * 4.0
        + PI * 2.15 / 3.0 * (2.1 * 2.1 + 2.1 * 4.25 + 4.25 * 4.25)
        + PI * 4.25 * 4.25 * 1.5;
    // Screw holes: counterbore r 5.5 from the face to 12 below it (mean depth 12), D6 below.
    let holes: f64 = [(0.0, -35.0), (0.0, 15.0)]
        .iter()
        .map(|&(x, y)| PI * 5.5 * 5.5 * 12.0 + PI * 9.0 * (z_top(x, y) - 12.0))
        .sum();
    // Recesses: disk r 8 in the face plane, 2 deep, clipped by the footprint (grid sum).
    let up = unit([-n[1] * n[0], 1.0 - n[1] * n[1], -n[1] * n[2]]);
    let side = [
        up[1] * n[2] - up[2] * n[1],
        up[2] * n[0] - up[0] * n[2],
        up[0] * n[1] - up[1] * n[0],
    ];
    let h = 0.02;
    let mut recesses = 0.0;
    for sign in [1.0, -1.0] {
        let c: Vec<f64> = (0..3)
            .map(|i| p[i] + 25.0 * up[i] + 32.0 * sign * side[i])
            .collect();
        let steps = (8.0 / h) as i64;
        for i in -steps..=steps {
            for j in -steps..=steps {
                let (a, b) = ((i as f64 + 0.5) * h, (j as f64 + 0.5) * h);
                if a * a + b * b > 64.0 {
                    continue;
                }
                let x = c[0] + a * side[0] + b * up[0];
                let y = c[1] + a * side[1] + b * up[1];
                if in_footprint(x, y) {
                    recesses += h * h * 2.0;
                }
            }
        }
    }
    let estimate = (plate + posts + peg - holes - recesses) / 1000.0;
    let rel = (estimate - ORACLE_SKELETON_CM3).abs() / ORACLE_SKELETON_CM3;
    eprintln!("estimate {estimate} cm³, recesses {recesses} mm³, rel {rel}");
    assert!(
        rel < 0.01,
        "estimate {estimate} cm³ (plate {plate}, posts {posts}, peg {peg}, holes {holes}, \
         recesses {recesses}), oracle {ORACLE_SKELETON_CM3}, rel {rel}"
    );
}
