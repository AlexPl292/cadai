use cad_evals::{score_solid, SolidMeasurement, SolidScore};
use cad_kernel::BBox;

// 10 mm cube at the origin: 10³ mm³ and six planar faces.
fn cube() -> SolidMeasurement {
    SolidMeasurement {
        volume: 1000.,
        bbox: BBox {
            min: [0.; 3],
            max: [10.; 3],
        },
        face_types: [("PLANE".into(), 6)].into(),
    }
}

#[test]
fn inclusive_limits_and_independent_verdicts() {
    for sign in [-1., 1.] {
        let mut m = cube();
        // bench/README.md: 1000 × 1e-6 = 0.001, coordinate limit 1e-5.
        m.volume += sign * 0.001;
        m.bbox.min[1] += sign * 1e-5;
        m.bbox.max[2] += sign * 1e-5;
        assert_eq!(
            score_solid(false, &m, &cube()).unwrap(),
            SolidScore {
                valid: false,
                volume: true,
                bbox: true,
                face_types: true
            }
        );
        m.volume += sign * 0.00001;
        m.face_types.insert("PLANE".into(), 5);
        assert_eq!(
            score_solid(true, &m, &cube()).unwrap(),
            SolidScore {
                valid: true,
                volume: false,
                bbox: true,
                face_types: false
            }
        );
        for i in 0..6 {
            let mut shifted = cube();
            if i < 3 {
                shifted.bbox.min[i] += sign * 1.01e-5;
            } else {
                shifted.bbox.max[i - 3] += sign * 1.01e-5;
            }
            assert!(!score_solid(true, &shifted, &cube()).unwrap().bbox);
        }
    }
}

#[test]
fn relative_volume_and_named_counts_are_independent() {
    // Unit cube: 1³ mm³, tolerance 1e-6 mm³.
    let mut unit = cube();
    unit.volume = 1.;
    unit.bbox.max = [1.; 3];
    let mut m = unit.clone();
    m.volume = 1.0005;
    let score = score_solid(true, &m, &unit).unwrap();
    assert!(!score.volume && score.face_types);
    for (name, count) in [("PLANE", 5), ("CYLINDER", 6)] {
        let mut m = unit.clone();
        m.face_types = [(name.into(), count)].into();
        let score = score_solid(true, &m, &unit).unwrap();
        assert!(score.volume && !score.face_types);
    }
}

#[test]
fn malformed_measurements_name_the_field() {
    for x in [0., -1., f64::NAN, f64::INFINITY] {
        let mut m = cube();
        m.volume = x;
        assert!(score_solid(true, &m, &cube())
            .unwrap_err()
            .contains("volume"));
        assert!(score_solid(true, &cube(), &m)
            .unwrap_err()
            .contains("volume"));
    }
    for x in [11., f64::NAN, f64::NEG_INFINITY] {
        let mut m = cube();
        m.bbox.min[2] = x;
        assert!(score_solid(true, &m, &cube()).unwrap_err().contains("bbox"));
        assert!(score_solid(true, &cube(), &m).unwrap_err().contains("bbox"));
    }
}
