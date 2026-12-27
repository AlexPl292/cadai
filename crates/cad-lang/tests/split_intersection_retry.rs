//! T283 acceptance checks: an intersection whose correct result is in several pieces never
//! gives a wrong solid from a retry. The plain OCCT run returns the right 2 pieces, which the
//! split check rejects; glue mode then returned the whole first operand (valid, one solid,
//! not larger than an operand), with a warning that the retry passed. A retry result is now
//! accepted only if its volume agrees with a valid plain result.
//!
//! Provenance of expected values: analytic.
//! - `keep = box(60, 60, 60, center=true) - box(70, 10, 40, center=true)`: a cube with a
//!   tunnel through x that spans y −5..5, z −20..20.
//! - Box bar `box(10, 50, 10, center=true)`: y −25..25, z −5..5. The tunnel removes y −5..5,
//!   so `bar ∩ keep` is two blocks 10 × 20 × 10: volume 4000 (the whole bar is 5000).
//! - Cylinder bar `cylinder(5, 50).rotate(90, axis=X).move(0, 25, 0)`: r 5 about the y axis,
//!   y −25..25, inside the tunnel's z range. `bar ∩ keep` = π·25·40 = 1000π (whole: 1250π).
//! - `body = box(40, 60, 20, center=true)` = 48000; the pins lie inside it (x ±5, y ±25,
//!   z ±5), so `body − pins` is one solid of 48000 − 4000 = 44000 or 48000 − 1000π.

use std::f64::consts::PI;

use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const KEEP: &str = "keep = box(60, 60, 60, center=true) - box(70, 10, 40, center=true)\n";
const BOX_BAR: &str = "bar = box(10, 50, 10, center=true)\n";
const CYL_BAR: &str = "bar = cylinder(5, 50).rotate(90, axis=X).move(0, 25, 0)\n";

/// Either an error, or a result of volume `expected` (1e-6 relative) in one solid when
/// `one_solid`. A retry warning is allowed only with the right volume, which the volume
/// check already requires.
fn error_or_volume(src: &str, expected: f64, one_solid: bool) {
    let m = match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(_) => return,
    };
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(
        (metrics.volume - expected).abs() <= 1e-6 * expected,
        "{src:?}: volume {}, expected {expected} (or an error); warnings: {:?}",
        metrics.volume,
        m.warnings
    );
    if one_solid {
        assert_eq!(metrics.solids, 1, "{src:?}");
    }
}

fn cases(bar: &str, pins: f64) {
    for pins_expr in ["bar & keep", "keep & bar"] {
        let cut = format!(
            "{bar}{KEEP}pins = {pins_expr}\nresult = box(40, 60, 20, center=true) - pins\n"
        );
        error_or_volume(&cut, 48000.0 - pins, true);
        let out = format!("{bar}{KEEP}result = {pins_expr}\n");
        error_or_volume(&out, pins, false);
    }
}

#[test]
fn box_bar_intersection_in_two_pieces_is_an_error_or_right() {
    cases(BOX_BAR, 4000.0);
}

#[test]
fn cylinder_bar_intersection_in_two_pieces_is_an_error_or_right() {
    cases(CYL_BAR, 1000.0 * PI);
}

#[test]
fn glue_retry_that_disagrees_with_the_valid_plain_result_is_rejected() {
    // Plain `bar & keep` is right (2 pieces, 4000) and the split check rejects it; the
    // injected glue retry returns the whole bar (5000), which passes every other check.
    let k = Faulty {
        inner: OcctKernel,
        fault: Fault::GlueRetryKeepsFirst,
    };
    let src = format!("{BOX_BAR}{KEEP}result = bar & keep\n");
    if let Ok(m) = eval(&k, &src) {
        let v = OcctKernel.volume(m.result()).unwrap();
        panic!(
            "the glue retry (volume {v}) disagrees with the plain result (4000) and must be \
             rejected; warnings: {:?}",
            m.warnings
        );
    }
}
