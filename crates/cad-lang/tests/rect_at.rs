//! T213 acceptance checks: `rect(w, h, at=[x, y])` centres the rectangle at `[x, y]`.
//!
//! Provenance of expected values: analytic. A `w` × `h` rectangle centred at `[x, y]` spans
//! x ± w/2 and y ± h/2 in plane coordinates; extruded by `t` its volume is w·h·t. On XZ local
//! x = +X, local y = +Z and the normal is −Y, so the extrusion spans y = −t..0.
//! The form of the errors is that of `circle` for the same argument.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

/// Asserts volume and bbox of `extrude(<profile>, 2)`.
fn assert_plate(profile: &str, volume: f64, min: [f64; 3], max: [f64; 3]) {
    let src = format!("result = extrude({profile}, 2)\n");
    let model = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{src}: {e}"));
    let m = OcctKernel.metrics(model.result()).unwrap();
    assert!(m.valid, "{src}");
    assert!((m.volume - volume).abs() < 1e-6 * volume, "{src}: {m:?}");
    for i in 0..3 {
        assert!((m.bbox.min[i] - min[i]).abs() < 1e-6, "{src}: {m:?}");
        assert!((m.bbox.max[i] - max[i]).abs() < 1e-6, "{src}: {m:?}");
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

const CENTRED: ([f64; 3], [f64; 3]) = ([20.0, 1.0, 0.0], [40.0, 9.0, 2.0]);

#[test]
fn at_is_the_centre() {
    let (min, max) = CENTRED;
    assert_plate("rect(20, 8, at=[30, 5])", 320.0, min, max);
    assert_plate("rect(20, 8, at=[30, 5], center=true)", 320.0, min, max);
    assert_plate("rect(20, 8, center=true, at=[30, 5])", 320.0, min, max);
}

#[test]
fn at_with_center_false_is_the_corner() {
    assert_plate(
        "rect(20, 8, at=[30, 5], center=false)",
        320.0,
        [30.0, 5.0, 0.0],
        [50.0, 13.0, 2.0],
    );
}

/// An explicit `at` at the plane origin centres; no `at` keeps the corner there. The
/// positional order `w, h, plane, center` holds.
#[test]
fn only_a_given_at_changes_the_rectangle() {
    let (min, max) = ([-10.0, -4.0, 0.0], [10.0, 4.0, 2.0]);
    assert_plate("rect(20, 8, at=[0, 0])", 320.0, min, max);
    assert_plate("rect(20, 8, center=true)", 320.0, min, max);
    assert_plate("rect(20, 8, XY, true)", 320.0, min, max);
    assert_plate("rect(20, 8)", 320.0, [0.0; 3], [20.0, 8.0, 2.0]);
}

#[test]
fn at_is_in_plane_coordinates() {
    assert_plate(
        "rect(20, 8, plane=XZ, at=[30, 5])",
        320.0,
        [20.0, -2.0, 1.0],
        [40.0, 0.0, 9.0],
    );
}

#[test]
fn names_of_the_point_are_those_of_circle() {
    let (min, max) = CENTRED;
    for name in ["pos", "position", "center"] {
        assert_plate(&format!("rect(20, 8, {name}=[30, 5])"), 320.0, min, max);
    }
}

/// `at` and a point in `center=` say the same thing twice.
#[test]
fn at_and_a_center_point_is_an_error() {
    let src = "r = rect(20, 8, at=[30, 5], center=[1, 2])\n";
    let e = err(src);
    assert!(e.message.contains("given twice"), "{e}");
    assert!(e.message.contains("`at`"), "{e}");
    assert_eq!((e.line, e.col), (1, src.find("center").unwrap() + 1));
}

#[test]
fn a_bad_at_reads_like_the_error_of_circle() {
    for value in ["5", "[1, 2, 3]", "[1]", "true"] {
        let rect_src = format!("w = 1\nr = rect(20, 8, at={value})\n");
        let rect = err(&rect_src);
        let circle = err(&format!("w = 1\nr = circle(20, at={value})\n"));
        assert_eq!(rect.message, circle.message.replace("`circle`", "`rect`"));
        assert_eq!(rect.hint, circle.hint);
        // Column of `at` in `r = rect(20, 8, at=...`.
        assert_eq!((rect.line, rect.col), (2, 17), "{rect}");
    }
    // A point of the wrong size in `center=` is the same error; a number there is no boolean.
    let e = err("r = rect(20, 8, center=[1, 2, 3])\n");
    assert!(e.message.contains("must have 2 numbers [x, y]"), "{e}");
    let e = err("r = rect(20, 8, center=5)\n");
    assert!(e.message.contains("true or false"), "{e}");
}

#[test]
fn usage_and_size_hint_name_at_as_the_centre() {
    for src in [
        "r = rect(20)\n",
        "r = rect(20, 8, colour=1)\n",
        "r = rect(0, 8)\n",
    ] {
        let e = err(src);
        assert!(e.hint.contains("at=[x, y]"), "{e}");
        assert!(e.hint.contains("centre"), "{e}");
    }
}
