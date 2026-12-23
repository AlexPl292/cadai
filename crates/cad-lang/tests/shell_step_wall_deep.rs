//! T235 acceptance checks: shell (t = 2, open bottom, arc joins) of a 200×200×40 block with
//! a step or a recess near a side wall, each exactly as deep as the wall.
//!
//! Provenance (analytic; the cavity keeps t from every kept face, cavity of the plain box
//! 196·196·38; h = depth of the step or recess):
//! - A, step x ∈ [100, 200] through the side walls: the cavity loses the slab under the
//!   step floor and a quarter-round strip along the step wall, both 196 long:
//!   V(h) = 200·200·40 − 100·200·h − 196²·38 + 196·(98h + ∫ over v ∈ [2 − h, 2] of
//!   √(4 − v²)). V(2) = 138608 + 196π = 139223.75216010.
//! - B, recess r 6 at (7, 100), 5 from the cavity side x = 2: under the floor the cavity
//!   loses the disk of radius ρ(v) = 6 + √(4 − v²) (v = height under the floor plane), cut
//!   at x = 2: V(h) = 200·200·40 − 36πh − 196²·38 + ∫ over v ∈ [2 − h, 2] of
//!   (πρ² − ρ²·acos(5/ρ) + 5√(ρ² − 25)). V(2) = 140285.97068935519 (mpmath quad, 30 digits).
//! - Oracle cross-check: build123d `offset(kind=Kind.ARC)` via `oracle/measure.py` gives
//!   A 139227.75217643724 / 139224.1521601198 and B 140285.3520226567 / 140285.90882477834
//!   at depths 1.99 / 1.999. The formulas give 139227.75217643699 / 139224.15216011993 and
//!   140285.35202197491 / 140285.9088223207 (≤ 5e-12 relative). At depth 2 build123d fails.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

fn assert_hollow(src: &str, want: f64) {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{src}\n{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid solid");
    assert_eq!(
        OcctKernel.metrics(m.result()).unwrap().solids,
        1,
        "one solid"
    );
    let got = OcctKernel.volume(m.result()).unwrap();
    assert!(
        (got - want).abs() <= 1e-6 * want,
        "got {got}, expected {want}"
    );
}

#[test]
fn step_through_the_side_walls_as_deep_as_the_wall() {
    let src = "result = (box(200, 200, 40, center=false) \
               - box(100, 200, 4, center=false).move(100, 0, 38)).faces(\"<Z\").shell(2)\n";
    assert_hollow(src, 138608.0 + 196.0 * std::f64::consts::PI);
}

#[test]
fn recess_near_a_side_wall_as_deep_as_the_wall() {
    let src = "result = (box(200, 200, 40, center=false) - cylinder(6, 4).move(7, 100, 38))\
               .faces(\"<Z\").shell(2)\n";
    assert_hollow(src, 140_285.970_689_355_2);
}
