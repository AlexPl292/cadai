use cad_evals::score_phase;

#[test]
fn default_band() {
    // 1 + 0.005 = 1.005.
    assert!(score_phase(true, 1.005, 1., None).unwrap());
    // 0.005 × 200 = 1, inclusive on both sides.
    for m in [199., 201.] {
        assert!(score_phase(true, m, 200., None).unwrap());
    }
    for m in [198.99, 201.01] {
        assert!(!score_phase(true, m, 200., None).unwrap());
    }
}

#[test]
fn validity_and_override() {
    assert!(!score_phase(false, 200., 200., None).unwrap());
    // 2% × 200 = 4, zero tolerance requires equality.
    assert!(score_phase(true, 204., 200., Some(0.02)).unwrap());
    assert!(!score_phase(true, 205., 200., Some(0.02)).unwrap());
    assert!(!score_phase(true, 200.1, 200., Some(0.)).unwrap());
}

#[test]
fn malformed_inputs() {
    for x in [-1., f64::NAN, f64::INFINITY, 0.] {
        assert!(score_phase(true, x, 1., None)
            .unwrap_err()
            .contains("measured"));
        assert!(score_phase(true, 1., x, None)
            .unwrap_err()
            .contains("official"));
        if x != 0. {
            assert!(score_phase(true, 1., 1., Some(x))
                .unwrap_err()
                .contains("tolerance"));
        }
    }
}
