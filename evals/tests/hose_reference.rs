//! T155: the M24×2 hose adapter reference (build123d oracle,
//! `evals/parts/hose_adapter_m24/oracle.py` since T141) is cross-checked with the closed form of each
//! feature, and the volume score catches the blog's lost thread or lost core.

use std::f64::consts::PI;
use std::path::Path;

use cad_evals::{load_reference, score_solid, SolidMeasurement};

fn reference() -> SolidMeasurement {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../bench/tasks/hose_adapter_m24/reference.json");
    load_reference(&path).unwrap()
}

/// ISO basic profile, P = 2: H = sqrt(3)/2 * P, thread depth 5H/8, minor radius r1 = 12 - 5H/8.
fn minor_radius() -> f64 {
    12.0 - 5.0 * 3f64.sqrt() / 16.0 * 2.0
}

/// Ridge volume over 12 mm. A screw-invariant solid has the same section area at every z, so
/// a slab of length L holds L/P turns of 2*pi * integral(r1..R) r*w(r) dr, where the ridge
/// width w(r) = 3P/4 - 2*tan30*(r - r1) (3P/4 at r1, crest flat P/8 at R = 12).
fn ridge_volume() -> f64 {
    let (p, r1, k) = (2.0, minor_radius(), (30f64).to_radians().tan());
    let f = |r: f64| (3.0 * p / 8.0 + k * r1) * r * r - 2.0 * k * r.powi(3) / 3.0;
    12.0 / p * 2.0 * PI * (f(12.0) - f(r1))
}

fn core_volume() -> f64 {
    PI * minor_radius().powi(2) * 12.0
}

/// core + ridge + hex (sqrt(3)/2 * 30^2 * 8) + shank d11 z 20..45 + three barbs (each a d14 -> d11
/// frustum 6 long minus the shank inside it: 54*pi) - channel d8 over 45.
fn formula() -> f64 {
    core_volume()
        + ridge_volume()
        + 3f64.sqrt() / 2.0 * 900.0 * 8.0
        + PI * 5.5 * 5.5 * 25.0
        + 162.0 * PI
        - PI * 16.0 * 45.0
}

#[test]
fn reference_follows_the_profile_formula() {
    let m = reference();
    // The oracle's helical flanks are B-spline approximations of the sweep (measured 6e-8
    // relative on the total with the T141 oracle); a lost ridge is 3.4 % of the volume.
    let f = formula();
    assert!(
        ((m.volume - f) / f).abs() < 1e-6,
        "oracle {} vs formula {f} (ridge {})",
        m.volume,
        ridge_volume()
    );
    // Hex corners at x = ±15/cos30 = ±10*sqrt(3), flats at y = ±15, part from z 0 to 45.
    let corner = 10.0 * 3f64.sqrt();
    for (axis, (lo, hi)) in [(-corner, corner), (-15.0, 15.0), (0.0, 45.0)]
        .into_iter()
        .enumerate()
    {
        assert!(
            (m.bbox.min[axis] - lo).abs() < 1e-5,
            "min {axis}: {:?}",
            m.bbox
        );
        assert!(
            (m.bbox.max[axis] - hi).abs() < 1e-5,
            "max {axis}: {:?}",
            m.bbox
        );
    }
    // Barbs are the only cones; the helical flanks are not analytic surfaces.
    assert_eq!(m.face_types.get("CONE"), Some(&3), "{:?}", m.face_types);
    let analytic = ["PLANE", "CYLINDER", "CONE"];
    assert!(
        m.face_types.keys().any(|k| !analytic.contains(&k.as_str())),
        "no thread flank face: {:?}",
        m.face_types
    );
}

#[test]
fn a_lost_thread_or_core_fails_the_volume_score() {
    // ModelRift's silent failure: a union that drops the thread core (or the ridge) still
    // gives a valid solid with the same bounding box. Only the volume catches it.
    let m = reference();
    for lost in [core_volume(), ridge_volume()] {
        let mut wrong = m.clone();
        wrong.volume -= lost;
        let score = score_solid(true, &wrong, &m).unwrap();
        assert!(!score.volume, "{lost} mm³ lost must fail the volume score");
        assert!(score.bbox, "the bbox does not see the loss");
    }
}
