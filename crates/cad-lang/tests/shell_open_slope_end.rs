//! T304 acceptance checks: shell of a part whose open back face meets a sloped face that runs
//! down to it (ModelMania 2004 phase 2, reduced), with the bottom open too.
//!
//! Provenance of expected values (t = 4, α = 20°):
//! - s1 = lowb (100 × 100 × 20) + a boss (x ±25, y 25..100) cut by a plane through
//!   (y = 100, z = 20) at α, so its top runs down to the back edge. Volume of q:
//!   100·100·20 + 50·tan α·75²/2 = 251183.314.
//!   Intersection join: cavity 92·96·16 + 42·tan α/2·(71 − d)², d = (4/cos α − 4)/tan α,
//!   shell 72102.771. cadai builds arc joins: the concave edges where the boss walls meet the
//!   top of lowb add spandrels to the cavity (area S = 16·(1 − π/4)): 42·S along y = 25, two
//!   corner pieces ∫₀⁴ (4 − √(16 − w²))² dw = 128 − 64/3 − 32π, and along each side wall
//!   (71 − 4/sin α)·S + (32/3)/tan α (the spandrel is cut by the inner ramp near the back).
//!   The back is open, so near the ramp's back edge E3 (y = 100, z = 20) a point whose foot
//!   on the ramp plane lies past E3 needs only to be 4 from E3: the cavity keeps a wedge
//!   above the inner ramp plane and z = 16, outside r = 4 around E3 (and around E1 at
//!   x = ±25). Cross-section a₀ = 16·(cot 80° − π/18) = 0.0287049 for |x| ≤ 25 − 4·sin α;
//!   at u = 25 − |x| < 4·sin α the lower bound w = 20 − z ≥ √(16 − u²) cuts it:
//!   a(u) = ∫ ((4 − w·cos α)/sin α − √(16 − w²)) dw over w ∈ [max(√(16 − u²), 4·cos α), 4]
//!   (Simpson in u). Wedge 1.4033846, so
//!   shell = 72102.7714264456 − 622.3579764264 − 1.4033846 = 71479.01006542669.
//!   Cross-check: build123d of boxes and cylinders, no `offset` (q minus the cavity
//!   92 × 96 × 16 ∪ ((x ±21, y ≥ 29) ∪ (x ±25, y ≥ 25, z ≤ 20) minus r = 4 cylinders on the
//!   three concave edges) under the inner ramp plane ∪ the wedge (a slab above the inner
//!   ramp plane and z = 16, past the plane through E3 normal to the ramp, minus r = 4
//!   cylinders on E3 and E1)), `oracle/measure.py`: 71479.01006076249, valid, bbox z max
//!   20 + 75·tan α = 47.29776756996517.
//! - Convex ramp control: box(100, 100, 80) ∩ the same cut, analytic
//!   100·(20·100 + tan α·100²/2) − 92·((20 − 4/cos α)·96 + tan α·96²/2) = 88640.30424525344.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const CUT: &str = "cut = box(400, 400, 200).move(-200, -200, -200)\
                   .rotate(-20, axis=X, origin=[0, 0, 0]).move(0, 100, 20)\n";

fn s1(open: &str, thickness: f64) -> String {
    format!(
        "lowb = box(100, 100, 20).move(-50, 0, 0)\n{CUT}\
         bossb = box(50, 75, 60).move(-25, 25, 0) & cut\n\
         q = lowb + bossb\n\
         result = shell(q, {open}, {thickness})\n"
    )
}

fn assert_rel(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs(),
        "got {got}, expected {want}"
    );
}

fn assert_near(got: f64, want: f64) {
    assert!((got - want).abs() <= 1e-6, "got {got}, expected {want}");
}

/// One valid solid: its volume and bbox.
fn measure(src: &str) -> (f64, [f64; 3], [f64; 3]) {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{src}\n{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid solid");
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert_eq!(metrics.solids, 1, "one solid");
    (
        OcctKernel.volume(m.result()).unwrap(),
        metrics.bbox.min,
        metrics.bbox.max,
    )
}

fn assert_s1(src: &str) {
    let (v, lo, hi) = measure(src);
    assert_rel(v, 71479.01006542669);
    let top = 20.0 + 75.0 * (20f64).to_radians().tan();
    for (got, want) in lo.iter().zip([-50.0, 0.0, 0.0]) {
        assert_near(*got, want);
    }
    for (got, want) in hi.iter().zip([50.0, 100.0, top]) {
        assert_near(*got, want);
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

#[test]
fn bottom_and_back_open_under_a_slope_shells() {
    assert_s1(&s1("q.faces(\"<Z\") + q.faces(\">Y\")", 4.0));
}

#[test]
fn back_and_bottom_open_in_the_other_order_shells() {
    assert_s1(&s1("q.faces(\">Y\") + q.faces(\"<Z\")", 4.0));
}

/// Guard: the convex ramp (no concave edge) with the same open faces keeps its shell.
#[test]
fn convex_ramp_keeps_its_shell() {
    let src = format!(
        "{CUT}q = box(100, 100, 80).move(-50, 0, 0) & cut\n\
         result = shell(q, q.faces(\"<Z\") + q.faces(\">Y\"), 4)\n"
    );
    let (v, _, _) = measure(&src);
    assert_rel(v, 88640.30424525344);
}

/// Guard: a wall too thick for the part fails, the error names both open faces and nothing
/// is returned.
#[test]
fn too_thick_wall_still_fails_and_names_the_open_faces() {
    let e = err(&s1("q.faces(\"<Z\") + q.faces(\">Y\")", 30.0));
    let text = e.to_string();
    assert!(text.contains("failed with the open 2 faces"), "{text}");
    assert!(text.contains("at (0, 100, 10)"), "{text}");
    assert!(text.contains("at (0, 50, 0)"), "{text}");
}
