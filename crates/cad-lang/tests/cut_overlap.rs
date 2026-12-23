//! T236 acceptance checks: a cut must remove exactly its overlap with the part,
//! V(a − b) = V(a) − V(a ∩ b). A valid result that removed less is an error ("gives a wrong
//! solid"), never a silent output.
//!
//! Provenance of expected values:
//! - Box cut (analytic): a = box 10³ = 1000; b = box 10×10×20 at (5, 5, −5) overlaps it in
//!   x 5..10, y 5..10, z 0..10: V(a ∩ b) = 5·5·10 = 250, so V(a − b) = 750.
//!   `Fault::DifferenceCutsHalf` cuts only b's lower half (z −5..5): it removes 5·5·5 = 125.
//! - Pocket: box 20×20×10, circle r 3 pocket 5 deep: V = 4000 − 45π.
//! - Ring reproducers (ModelMania 2015 P1, issue #236): the Ø10 hole goes through both
//!   5 mm lug plates, 2·π·5²·5 = 785.398; the Ø50 bore lies inside the Ø60 ring,
//!   π·25²·20 = 39269.908; removed in total 40055.306. V(b) from the build123d oracle (OCP,
//!   OCCT 8.0.1) on cadai's STEP of `b`: hull lugs 64266.134, slot lugs 63648.761. So the
//!   results are 24210.828 and 23593.455 (the oracle's own cut gives the same values).
//! - Error positions: a binary operation at its operator, a call at its name; columns counted
//!   with `awk '{print index($0, "-")}'`.

use std::f64::consts::PI;

use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const BOX_CUT: &str = "a = box(10, 10, 10)\nb = box(10, 10, 20).move(5, 5, -5)\nresult = a - b";
const POCKET: &str =
    "p = box(20, 20, 10)\nresult = p.pocket(circle(3, at=[10, 10], plane=p.face(\">Z\")), 5)";

const RING_HULL: &str = "\
lug = hull([circle(8, at=[-37.5, 0]), circle(8 + 27.5 * sin(15), at=[-10, 0])])
p = extrude(fillet2d(circle(30) + lug + lug.rotate(120) + lug.rotate(240), 8), 5)
b = cylinder(30, 20) + p + p.move(0, 0, 15)
result = b - cylinder(5, 20).move(-37.5, 0, 0) - cylinder(25, 20)";

const RING_SLOT: &str = "\
lug = slot_center(27.5, 16).move(-23.75, 0)
p = extrude(fillet2d(circle(30) + lug + lug.rotate(120) + lug.rotate(240), 8), 5)
b = cylinder(30, 20) + p + p.move(0, 0, 15)
result = b - cylinder(5, 20).move(-37.5, 0, 0) - cylinder(25, 20)";

fn volume_of(src: &str) -> f64 {
    match eval(&OcctKernel, src) {
        Ok(m) => {
            assert!(m.warnings.is_empty(), "warnings: {:?}", m.warnings);
            OcctKernel.volume(m.result()).unwrap()
        }
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn faulty(fault: Fault, src: &str) -> LangError {
    let k = Faulty {
        inner: OcctKernel,
        fault,
    };
    match eval(&k, src) {
        Ok(m) => panic!(
            "expected an error for {src:?} with {fault:?}, got volume {}",
            k.volume(m.result()).unwrap()
        ),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

#[test]
fn a_box_cut_that_overlaps_the_part_partly_gives_the_exact_volume() {
    let v = volume_of(BOX_CUT);
    assert!((v - 750.0).abs() < 1e-6, "volume {v}, expected 750");
}

#[test]
fn a_cut_that_removes_only_half_its_overlap_is_a_wrong_solid() {
    let e = faulty(Fault::DifferenceCutsHalf, BOX_CUT);
    assert_eq!((e.line, e.col), (3, 12), "wrong position: {e}");
    assert!(e.to_string().contains("gives a wrong solid"), "{e}");
}

#[test]
fn a_pocket_that_removes_too_little_is_a_wrong_solid() {
    let v = volume_of(POCKET);
    assert!((v - (4000.0 - 45.0 * PI)).abs() < 1e-6, "volume {v}");
    let e = faulty(Fault::DifferenceCutsHalf, POCKET);
    assert_eq!((e.line, e.col), (2, 12), "wrong position: {e}");
    assert!(e.to_string().contains("gives a wrong solid"), "{e}");
}

/// `src` gives `expected` (to 1e-6 relative), or an error that names the wrong solid.
fn right_volume_or_wrong_solid(src: &str, expected: f64) {
    match eval(&OcctKernel, src) {
        Ok(m) => {
            let v = OcctKernel.volume(m.result()).unwrap();
            assert!(
                (v - expected).abs() <= 1e-6 * expected,
                "valid result with volume {v}, expected {expected}"
            );
        }
        Err(e) => {
            assert_eq!(e.line, 4, "wrong line: {e}");
            assert!(e.to_string().contains("gives a wrong solid"), "{e}");
        }
    }
}

#[test]
fn the_ring_bore_through_hull_lug_plates_is_not_a_silent_wrong_cut() {
    right_volume_or_wrong_solid(RING_HULL, 64266.134 - 40055.306);
}

#[test]
fn the_ring_bore_through_slot_lug_plates_is_not_a_silent_wrong_cut() {
    right_volume_or_wrong_solid(RING_SLOT, 63648.761 - 40055.306);
}
