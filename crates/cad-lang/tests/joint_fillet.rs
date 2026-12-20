//! T177 acceptance checks: a joint fillet that build123d makes works in cadai too.
//!
//! Model: the reduced ModelMania 2003 joint (T177 issue): a sphere cut flush by the top plane,
//! joined by a slab. The 8 selected edges run from the concave sphere/slab edges into the
//! convex edges of the top plane.
//!
//! Provenance of the expected volumes: build123d 0.14 / OCP 8.0.1, `fillet` of the 8 edges
//! (bbox min x >= 70, min z >= 1) on cadai's STEP export of `body` (`cad export`), measured
//! with `oracle/measure.py` (adaptive Gauss-Kronrod, relative error 1e-9). Converged: OCCT's
//! `BRepGProp` on the same solids gives 197477.1554 and 197306.7630 (8e-9 relative).
//! At radius 12, build123d fails too ("no starting solution" at (110, 17.75, 50) and
//! (110, 14.19, 40)).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const BASE: &str = "sph = sphere(35).move(110, 50, 25) & box(80, 80, 50).move(70, 10, 0)\n\
                    slab = box(110, 40, 10).move(0, 10, 40)\n\
                    body = sph + slab\n\
                    sel = body.edges(min_x=70, min_z=1)\n";

/// `oracle/measure.py`, build123d fillet of the 8 edges, radius 3.
const ORACLE_R3: f64 = 197477.15376701116;
/// `oracle/measure.py`, build123d fillet of the 8 edges, radius 1.
const ORACLE_R1: f64 = 197306.76191301056;

fn check_volume(radius: &str, expected: f64) {
    let src = format!("{BASE}result = sel.fillet({radius})\n");
    let model = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("fillet({radius}) fails: {e}"));
    let m = OcctKernel.metrics(model.result()).expect("metrics");
    assert!(m.valid, "fillet({radius}): the result is not valid");
    assert_eq!(m.solids, 1, "fillet({radius}): one solid");
    let rel = (m.volume - expected).abs() / expected;
    assert!(
        rel <= 1e-4,
        "fillet({radius}): volume {} vs oracle {expected} (relative {rel:e})",
        m.volume
    );
}

#[test]
fn joint_fillet_radius_3_matches_oracle() {
    check_volume("3", ORACLE_R3);
}

#[test]
fn joint_fillet_radius_1_matches_oracle() {
    check_volume("1", ORACLE_R1);
}

#[test]
fn joint_fillet_too_large_is_a_clear_error() {
    let src = format!("{BASE}result = sel.fillet(12)\n");
    let e = match eval(&OcctKernel, &src) {
        Ok(_) => panic!("fillet(12) is larger than the slab: expected an error"),
        Err(e) => e,
    };
    assert!(e.message.contains("fillet"), "names the operation: {e}");
    assert!(!e.hint.trim().is_empty(), "has a hint: {e}");
}
