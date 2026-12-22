//! T072 acceptance checks: booleans of solids that share a cylindrical face.
//!
//! The faults depend on where the seam of a cylinder (local angle 0) lies, so each check
//! turns the boss through several angles. The volume never depends on the angle.
//!
//! Provenance of expected values: analytic.
//! - Disc r 10 with a tab [-30, 0] × [-3, 3]: the tab area outside the disc is
//!   180 − ∫₋₃³ √(100 − y²) dy = 180 − (3·√91 + 100·asin(0.3)) (asin in radians).
//!   `tab + cylinder(10, 20)` = 2000π + 5 · that area; `tab & cylinder(10, 20)` = the disc
//!   extruded 5 = 500π.
//! - Pocket along a boss: block 40 × 20 × 12 at x ∈ [-40, 0] plus cylinder r 10 h 20 at the
//!   origin: 9600 + 2000π − 600π (the left half disc overlaps the block, 12 high).
//!   The pocket rect [-35, 0] × [-7, 7] minus the disc r 10, depth 9:
//!   9 · (490 − ∫₋₇⁷ √(100 − y²) dy) = 9 · (490 − (7·√51 + 100·asin(0.7))).
//! - Three bosses r 10 at (0, 0), (50, 0), (25, 40), joined by the hull of their circles,
//!   8 high; bosses 20 high. Hull of equal circles = triangle + r · perimeter + π·r²:
//!   1000 + 10 · (50 + 2·√(25² + 40²)) + 100π; V = 8 · hull + 3 · 100π · 12.

use std::f64::consts::PI;
use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

/// Evaluates in a thread: some of these inputs made OCCT loop forever.
fn metrics(src: &str) -> Metrics {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let out = match eval(&OcctKernel, &owned) {
            Ok(m) => OcctKernel
                .metrics(m.result())
                .map_err(|e| format!("metrics failed: {e}")),
            Err(e) => Err(format!("{e}")),
        };
        let _ = tx.send(out);
    });
    match rx.recv_timeout(HANG_GUARD) {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => panic!("expected success for {src:?}, got: {e}"),
        Err(_) => panic!("{src:?} did not finish in {HANG_GUARD:?}"),
    }
}

fn assert_solid(src: &str, want: f64) {
    let m = metrics(src);
    assert!(m.valid, "invalid result for {src:?}");
    assert_eq!(m.solids, 1, "solid count for {src:?}");
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume {} for {src:?}, expected {want}",
        m.volume
    );
}

const ANGLES: [u32; 8] = [0, 45, 90, 135, 180, 225, 270, 315];

const TAB: &str = "tab = extrude(circle(10) + rect(30, 6, plane=plane([-30, -3, 0], Z)), 5)";

fn tab_outside_disc() -> f64 {
    180.0 - (3.0 * 91f64.sqrt() + 100.0 * 0.3f64.asin())
}

#[test]
fn union_with_a_boss_on_the_tab_outline() {
    let want = 2000.0 * PI + 5.0 * tab_outside_disc();
    assert!((want - 6887.748).abs() < 1e-3);
    for a in ANGLES {
        assert_solid(
            &format!("{TAB}\nresult = tab + rotate(cylinder(10, 20), {a})"),
            want,
        );
    }
}

#[test]
fn intersection_with_a_boss_on_the_tab_outline() {
    for a in ANGLES {
        assert_solid(
            &format!("{TAB}\nresult = tab & rotate(cylinder(10, 20), {a})"),
            500.0 * PI,
        );
    }
}

#[test]
fn pocket_along_a_boss() {
    let pocket = 9.0 * (490.0 - (7.0 * 51f64.sqrt() + 100.0 * 0.7f64.asin()));
    let want = 9600.0 + 1400.0 * PI - pocket;
    assert!((want - 10735.997).abs() < 1e-3);
    for a in ANGLES {
        let src = format!(
            "part = move(extrude(rect(40, 20), 12), -40, -10, 0) + rotate(cylinder(10, 20), {a})\n\
             pk = rect(35, 14, plane=plane([-35, -7, 12], Z)) - circle(10, plane=XY.offset(12))\n\
             result = part.pocket(pk, 9)"
        );
        assert_solid(&src, want);
    }
}

/// Review check: overlapping coaxial cylinders of one radius still merge into one
/// cylinder r 10, h 30 (analytic: 2 planes + 1 cylinder face, 3000π). With the seams
/// opposite (180°) the result had 6 faces before T072 too (UnifySameDomain does not
/// merge those halves), so that angle is not part of this regression check.
#[test]
fn stacked_coaxial_cylinders_stay_one_face() {
    for a in [0, 90, 270] {
        let src =
            format!("result = cylinder(10, 20) + rotate(cylinder(10, 20), {a}).move(0, 0, 10)");
        let m = metrics(&src);
        assert!(m.valid, "invalid result for {src:?}");
        assert_eq!(m.faces, 3, "face count for {src:?}");
        assert!((m.volume - 3000.0 * PI).abs() <= 1e-6 * 3000.0 * PI);
    }
}

#[test]
fn three_bosses_on_a_hull_arm() {
    let hull = 1000.0 + 10.0 * (50.0 + 2.0 * (25f64 * 25.0 + 40.0 * 40.0).sqrt()) + 100.0 * PI;
    let want = 8.0 * hull + 3.0 * 100.0 * PI * 12.0;
    for a in [0, 90, 180, 270] {
        let src = format!(
            "arm = extrude(hull([circle(10), circle(10, at=[50, 0]), circle(10, at=[25, 40])]), 8)\n\
             b = rotate(cylinder(10, 20), {a})\n\
             result = arm + b + b.move(50, 0, 0) + b.move(25, 40, 0)"
        );
        assert_solid(&src, want);
    }
}
