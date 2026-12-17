use cad_kernel::{Kernel, OcctKernel};

#[test]
fn box_2x3x4_has_volume_24_and_is_valid() {
    let k = OcctKernel;
    let b = k.make_box(2.0, 3.0, 4.0).expect("make_box(2, 3, 4)");
    // Provenance: analytic, V = dx * dy * dz = 2 * 3 * 4.
    let expected = 24.0;
    let v = k.volume(&b).expect("volume");
    assert!(
        (v - expected).abs() <= 1e-9,
        "volume {v}, expected {expected}"
    );
    assert!(
        k.is_valid(&b).expect("is_valid"),
        "box must pass BRepCheck_Analyzer"
    );
}

#[test]
fn occt_exception_becomes_err_not_abort() {
    let k = OcctKernel;
    // BRepPrimAPI_MakeBox.hxx documents: Standard_DomainError if dx, dy or dz
    // is <= Precision::Confusion(). The error must come from that OCCT exception.
    let err = match k.make_box(0.0, 3.0, 4.0) {
        Ok(_) => panic!("flat box must be an error"),
        Err(e) => e,
    };
    let text = err.to_string();
    assert!(
        text.contains("Standard_DomainError"),
        "error must name the OCCT exception, got: {text}"
    );
    assert!(
        text.contains("make_box"),
        "error must name the operation, got: {text}"
    );

    // The process survives and the kernel still works after the exception.
    let b = k
        .make_box(1.0, 1.0, 1.0)
        .expect("kernel usable after exception");
    let v = k.volume(&b).expect("volume");
    // Provenance: analytic, 1 * 1 * 1.
    assert!((v - 1.0).abs() <= 1e-9, "volume {v}, expected 1");
}

#[test]
fn negative_size_is_err() {
    let k = OcctKernel;
    assert!(
        k.make_box(-1.0, 3.0, 4.0).is_err(),
        "negative size must be an error"
    );
}

#[test]
fn bad_size_error_names_the_argument() {
    let k = OcctKernel;
    for (dx, dy, dz, name) in [(-1.0, 3.0, 4.0, "dx"), (1.0, f64::NAN, 4.0, "dy")] {
        let text = match k.make_box(dx, dy, dz) {
            Ok(_) => panic!("make_box({dx}, {dy}, {dz}) must be an error"),
            Err(e) => e.to_string(),
        };
        assert!(
            text.contains(name) && text.contains("make_box"),
            "error must name make_box and {name}, got: {text}"
        );
    }
}
