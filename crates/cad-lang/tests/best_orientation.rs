//! T167 acceptance checks: `best_orientation(part, nozzle=0.4, max_overhang=45, bed=[x, y, z])`
//! tries every stable flat-face orientation, lists each with its support area and height,
//! and returns the `up` direction with the least support (ties: lower height).
//!
//! Provenance (analytic; a candidate rests on a planar face with outward normal n, so
//! up = −n; it is stable when the centre of mass lies above the face; support area as in
//! `printability`: the shadow ∫ (−n·z) dA of the region steeper than 45° from vertical):
//! - T-shape: bar 50 × 20 × 10 (x −25..25, y −10..10, z 30..40) on a round stem r 5
//!   (z 0..35, into the bar). Centre of mass: bar V = 10000 at z = 35, stem below the bar
//!   V = 30 · 25π = 2356.194 at z = 15 → z_c = (350000 + 35342.92) / 12356.19 = 31.186,
//!   x_c = y_c = 0. Planar faces: bar top, stem disk, bar y = ±10, bar x = ±25, bar
//!   underside (not on the hull: the stem goes lower).
//!   - up = [0, 0, −1] (bar top on the bed): nothing overhangs → support 0, height 40.
//!   - up = [0, 0, 1] (on the disk, r 5 around x_c, y_c): the bar underside faces down,
//!     1000 − 25π = 921.4602 (wall on no side, so not a bridge); height 40.
//!   - bar sides y = ±10 (z 30..40 holds z_c) and ends x = ±25 (z 30..40, y −10..10):
//!     stable; the stem lies horizontal, its lower strip within 45° of straight down
//!     needs support: shadow L · 2r · sin 45° = 30 · 10 · 0.7071068 = 212.1320.
//!
//!   Result: 6 candidates, pick up = [0, 0, −1], support 0.
//! - Box 10 × 20 × 30: 6 faces, each stable, nothing overhangs → support 0; heights
//!   10, 10, 20, 20, 30, 30; pick: height 10, up = ±x. With bed [25, 25, 100], up = ±x
//!   has footprint 20 × 30 and up = ±y 10 × 30 (no fit, even turned); up = ±z 10 × 20
//!   fits → pick up = ±z, height 30.
//! - L-bracket: base 40 × 20 × 5 and upright 5 × 20 × 30 (x 0..5). Centre of mass:
//!   base V 4000 at (20, 10, 2.5), upright above the base V 2500 at (2.5, 10, 17.5) →
//!   (13.269, 10, 8.269). Hull faces: bottom z = 0 (height 30), outer x = 0 (height 40),
//!   sides y = 0 and y = 20 (height 20), base end x = 40 (z 0..5 does not hold z_c 8.27 →
//!   unstable), upright top z = 30 (x 0..5 does not hold x_c 13.27 → unstable). Every
//!   stable candidate needs no support → 4 candidates, pick up = ±y, height 20.
//! - Cone tip: sphere r 10 at the origin and a cone r 3 → 0.3, z 0..15, axis at x = 5.
//!   The only planar faces: the tip disk (r 0.3 at x = 5, z = 15; on the hull: all else
//!   is lower) and the cone base inside the sphere (gone after the union). The centre of
//!   mass is at x ≤ 5 · V_cone / V ≤ 5 · 157 / 4189 < 0.2, outside x 4.7..5.3 → no stable
//!   orientation → error.
//! - A sphere has no planar face → error.

use std::rc::Rc;

use cad_kernel::OcctKernel;
use cad_lang::{eval, BestOrientation, LangError, Model, Session};

const T_SHAPE: &str = "bar = box(50, 20, 10).move(-25, -10, 30)\n\
     stem = cylinder(5, 35)\n\
     t = bar + stem\n";

const L_BRACKET: &str = "base = box(40, 20, 5)\n\
     upright = box(5, 20, 30)\n\
     l = base + upright\n";

const CONE_TIP: &str = "ball = sphere(10)\n\
     spike = cone(3, 0.3, 15).move(5, 0, 0)\n\
     part = ball + spike\n";

fn ok(src: &str) -> Model<cad_kernel::OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

/// The single best_orientation result of the program `src`.
fn orient(src: &str) -> Rc<BestOrientation> {
    let m = ok(src);
    assert_eq!(m.orientations.len(), 1, "one result expected");
    Rc::clone(&m.orientations[0])
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1.0)
}

fn same_dir(a: [f64; 3], b: [f64; 3]) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() <= 1e-9)
}

/// The candidate with `up`.
fn candidate(o: &BestOrientation, up: [f64; 3]) -> &cad_lang::OrientationCandidate {
    o.candidates
        .iter()
        .find(|c| same_dir(c.up, up))
        .unwrap_or_else(|| panic!("no candidate up {up:?} in {:?}", o.candidates))
}

#[test]
fn t_shape_prints_with_the_bar_on_the_bed() {
    let o = orient(&format!("{T_SHAPE}o = best_orientation(t)\n"));
    assert_eq!(o.candidates.len(), 6, "{:?}", o.candidates);
    let best = &o.candidates[o.best];
    assert!(same_dir(best.up, [0.0, 0.0, -1.0]), "{best:?}");
    assert_eq!(best.support_area, 0.0, "{best:?}");
    assert!(close(best.height, 40.0, 1e-9), "{best:?}");
    let disk = candidate(&o, [0.0, 0.0, 1.0]);
    assert!(
        close(
            disk.support_area,
            1000.0 - 25.0 * std::f64::consts::PI,
            1e-9
        ),
        "{disk:?}"
    );
    for up in [
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
    ] {
        let c = candidate(&o, up);
        assert!(close(c.support_area, 212.13203435596427, 1e-2), "{c:?}");
    }
}

#[test]
fn the_result_is_an_up_direction_for_printability() {
    let m = ok(&format!(
        "{T_SHAPE}o = best_orientation(t)\n\
         expect(printability(t, up=o), support_area=0)\n\
         result = t\n"
    ));
    assert_eq!(m.checks.len(), 1, "{:?}", m.checks);
    assert!(m.checks[0].passed(), "{:?}", m.checks);
}

#[test]
fn box_picks_the_lowest_of_six_supportless_orientations() {
    let o = orient("b = box(10, 20, 30)\no = best_orientation(b)\n");
    assert_eq!(o.candidates.len(), 6, "{:?}", o.candidates);
    assert!(o.candidates.iter().all(|c| c.support_area == 0.0));
    let mut heights: Vec<f64> = o.candidates.iter().map(|c| c.height).collect();
    heights.sort_by(f64::total_cmp);
    for (h, want) in heights.iter().zip([10.0, 10.0, 20.0, 20.0, 30.0, 30.0]) {
        assert!(close(*h, want, 1e-9), "{heights:?}");
    }
    let best = &o.candidates[o.best];
    assert!(close(best.height, 10.0, 1e-9), "{best:?}");
    assert!(close(best.up[0].abs(), 1.0, 1e-9), "{best:?}");
}

#[test]
fn box_on_a_small_bed_picks_the_orientation_that_fits() {
    let o = orient("b = box(10, 20, 30)\no = best_orientation(b, bed=[25, 25, 100])\n");
    let best = &o.candidates[o.best];
    assert!(close(best.up[2].abs(), 1.0, 1e-9), "{best:?}");
    assert!(close(best.height, 30.0, 1e-9), "{best:?}");
    assert_eq!(best.fits_bed, Some(true), "{best:?}");
}

#[test]
fn l_bracket_lies_on_its_side() {
    let o = orient(&format!("{L_BRACKET}o = best_orientation(l)\n"));
    assert_eq!(o.candidates.len(), 4, "{:?}", o.candidates);
    assert!(o.candidates.iter().all(|c| c.support_area == 0.0));
    for (up, h) in [
        ([0.0, 0.0, 1.0], 30.0),
        ([1.0, 0.0, 0.0], 40.0),
        ([0.0, 1.0, 0.0], 20.0),
        ([0.0, -1.0, 0.0], 20.0),
    ] {
        let c = candidate(&o, up);
        assert!(close(c.height, h, 1e-9), "{c:?}");
    }
    let best = &o.candidates[o.best];
    assert!(close(best.up[1].abs(), 1.0, 1e-9), "{best:?}");
    assert!(close(best.height, 20.0, 1e-9), "{best:?}");
}

#[test]
fn cone_tip_too_small_to_stand_on_is_an_error() {
    let e = err(&format!("{CONE_TIP}o = best_orientation(part)\n"));
    assert_eq!(e.line, 4, "{e}");
    assert!(e.message.contains("stable"), "{e}");
    assert!(e.hint.contains("up="), "{e}");
}

#[test]
fn part_without_a_flat_face_is_an_error() {
    let e = err("b = sphere(10)\no = best_orientation(b)\n");
    assert_eq!(e.line, 2, "{e}");
    assert!(e.message.contains("flat face"), "{e}");
    assert!(e.hint.contains("up="), "{e}");
}

#[test]
fn bad_arguments_are_clear_errors() {
    // `nozzle` starts at col 25 of `o = best_orientation(b, nozzle=0)`.
    let e = err("b = box(1, 1, 1)\no = best_orientation(b, nozzle=0)\n");
    assert_eq!((e.line, e.col), (2, 25), "{e}");
    assert!(e.message.contains("nozzle"), "{e}");
    let e = err("b = box(1, 1, 1)\no = best_orientation(b, max_overhang=90)\n");
    assert!(e.message.contains("max_overhang"), "{e}");
    let e = err("b = box(1, 1, 1)\no = best_orientation(b, bed=[220, 0, 250])\n");
    assert!(e.message.contains("bed"), "{e}");
}

/// Review check. Box 60 × 40 × 20 with four through holes r 3 along z. up = +x and
/// up = −x are mirror images, so their support areas are equal. Each hole lies horizontal,
/// and its roof strip within 45° of straight down needs support: 4 · L · 2r · sin 45° =
/// 4 · 20 · 6 · 0.7071068 = 339.4113.
#[test]
fn mirror_orientations_measure_the_same_support() {
    let o = orient(
        "b = box(60, 40, 20)\n\
         h = cylinder(3, 20)\n\
         p = b - h.move(10, 10, 0) - h.move(50, 10, 0) - h.move(10, 30, 0) - h.move(50, 30, 0)\n\
         o = best_orientation(p)\n",
    );
    let plus = candidate(&o, [1.0, 0.0, 0.0]).support_area;
    let minus = candidate(&o, [-1.0, 0.0, 0.0]).support_area;
    assert!(close(plus, 339.41125496954277, 1e-2), "{plus}");
    assert!(close(minus, 339.41125496954277, 1e-2), "{minus}");
    assert!(close(plus, minus, 1e-4), "+x {plus} vs -x {minus}");
}

#[test]
fn observation_lists_the_candidates() {
    let mut s = Session::new(&OcctKernel);
    let text = s
        .eval(&format!("{T_SHAPE}o = best_orientation(t)\nresult = t\n"))
        .unwrap();
    assert!(text.contains("best_orientation"), "{text}");
    assert!(text.contains("up [0, 0, -1]"), "{text}");
    assert!(text.contains("up [0, 0, 1]"), "{text}");
    assert!(text.contains("support 921.46"), "{text}");
    assert!(text.contains("height 40"), "{text}");
}
