//! T234 acceptance check: shell of a block whose round recess is exactly as deep as the
//! wall, so the recess floor lies on the plane of the cavity top.
//!
//! Provenance of the expected value (arc joins, thickness t = 2, open bottom):
//! - Analytic: the cavity keeps t from every kept face. The plain box shell is
//!   200·200·40 − 196·196·38 = 140192. The recess removes π·6²·2 from the part, and the
//!   cavity steps down under it by ∫ over d ∈ [0, 2] of π(6 + √(4 − d²))² =
//!   π(72 + 12π + 16/3). Shell = 140192 + 12π² + 16π/3 = 140327.19041363.
//! - Oracle cross-check: build123d `offset(kind=Kind.ARC)` via `oracle/measure.py` agrees
//!   with the same formula at recess depths 1.99 (140326.31077188) and 1.999
//!   (140327.10244904), each to 1e-9 relative. At depth 2 build123d returns 139965.805,
//!   the box shell minus the recess: the recess floor then lies on the cavity top, a wall of
//!   0 instead of 2. That value is wrong, so it is not used.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

#[test]
fn recess_as_deep_as_the_wall_keeps_the_wall_under_its_floor() {
    let src = "result = (box(200, 200, 40, center=false) - cylinder(6, 4).move(20, 20, 38))\
               .faces(\"<Z\").shell(2)\n";
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{src}\n{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid solid");
    assert_eq!(
        OcctKernel.metrics(m.result()).unwrap().solids,
        1,
        "one solid"
    );
    let pi = std::f64::consts::PI;
    let want = 140192.0 + 12.0 * pi * pi + 16.0 * pi / 3.0;
    let got = OcctKernel.volume(m.result()).unwrap();
    assert!(
        (got - want).abs() <= 1e-6 * want,
        "got {got}, expected {want}"
    );
}
