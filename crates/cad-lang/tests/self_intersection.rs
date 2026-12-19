//! T140 acceptance checks (language part): a sweep or loft whose solid intersects itself is
//! an error at the call, naming the function, the cause and a way out.
//!
//! Provenance (no expected value comes from cadai):
//! - Loop: a disk of radius 2 swept along a path whose last leg runs along the first leg
//!   (both on x = 0, z ∈ [0, 10]); every bend radius (5) is larger than the profile reach
//!   (2), so only the solid-level check can see it (analytic). build123d 0.14: same sweep,
//!   `is_valid` true, OCP `BRepAlgoAPI_Check` reports `BOPAlgo_SelfIntersect`.
//! - Twisted loft: an L profile at z 0 and 20 and the same L turned by 180° about Z at
//!   z 10. build123d 0.14 `Solid.make_loft` of the same wires: `is_valid` true, OCP
//!   `BRepAlgoAPI_Check` reports `BOPAlgo_SelfIntersect` (T140 Research).
//!
//! Positions follow the parser convention: a function call is at its name (col 10 after
//! `result = `).

use cad_kernel::OcctKernel;
use cad_lang::{eval, LangError};

const L: &str = "[[0, 0], [20, 0], [20, 4], [4, 4], [4, 12], [0, 12]]";

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn assert_self_intersection(e: &LangError, fname: &str) {
    let text = e.message.to_lowercase();
    assert!(text.contains(&format!("`{fname}`")), "{e}");
    assert!(text.contains("intersects itself"), "{e}");
}

#[test]
fn sweep_whose_path_runs_back_over_itself_is_an_error() {
    let e = err(
        "result = sweep(circle(2), path3d([[0, 0, 0], [0, 0, 20], arc([5, 0, 25], [10, 0, 20]), \
         [10, 0, 0], arc([5, 0, -5], [0, 0, 0]), [0, 0, 10]]))\n",
    );
    assert_eq!((e.line, e.col), (1, 10), "{e}");
    assert_self_intersection(&e, "sweep");
}

#[test]
fn loft_through_a_section_turned_by_180_degrees_is_an_error() {
    let e = err(&format!(
        "result = loft([polygon({L}), polygon({L}, plane=XY.offset(10)).rotate(180), \
         polygon({L}, plane=XY.offset(20))])\n"
    ));
    assert_eq!((e.line, e.col), (1, 10), "{e}");
    assert_self_intersection(&e, "loft");
}
