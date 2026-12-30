//! T305 acceptance checks: shell of a part whose convex round is a spline blend between two
//! curved faces (ModelMania 2011 phase 2, reduced): a hull profile (r20 circles at x = ±30
//! joined by concave R40 arcs) extruded 30, cut by an R70 cylinder on the y axis through
//! z = −40, its top edges rounded R3, shelled with the bottom open.
//!
//! Provenance of expected values (build123d, no `offset` on a solid; `oracle/measure.py`):
//! - V(rounded) = 73407.70463200571: the same part built in build123d (the profile from
//!   circles, a rectangle between the tangent points and the R40 circles subtracted; the
//!   four top edges filleted R3).
//! - t = 3 = R: the inward offset of the sharp part with sharp inner edges (the inward offset
//!   of an R3 round by 3 is its spine curve): inner = extrude(profile offset by 3: r17
//!   circles, R43 arcs) ∩ cylinder R67, V = 49952.3366983524. Cross-check: the 1D integral
//!   ∫ w(x)·(√(67² − x²) − 40) dx over the offset profile (scipy `quad`) is 49952.33676474768
//!   (1.3e-9 relative). Shell 73407.70463200571 − 49952.3366983524 = 23455.36793365331.
//! - t = 2 < R: inner2 = extrude(profile offset by 2) ∩ cylinder R68 with its top edges
//!   rounded R1 (the offset by t of a rolling-ball round R is the round R − t between the
//!   offset faces), V = 57294.44100633811. Shell 16113.263625667605.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

fn part(thickness: f64) -> String {
    format!(
        "prof = hull([circle(20, at=[-30, 0]), circle(20, at=[30, 0])], radius=40)\n\
         block = extrude(prof, 30)\n\
         dome = cylinder(70, 60).rotate(90, X).move(0, 30, -40)\n\
         outer = block & dome\n\
         rounded = outer.edges(\">Z\").fillet(3)\n\
         result = rounded.shell(rounded.faces(\"<Z\"), {thickness})\n"
    )
}

fn assert_rel(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs(),
        "got {got}, expected {want}"
    );
}

/// One valid solid with the part's bbox (to 1e-4: the spline rounds approximate the true
/// round, build123d's own bbox of the rounded part is 2.5e-6 off); returns its volume.
fn shelled_volume(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{src}\n{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid solid");
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert_eq!(metrics.solids, 1, "one solid");
    let lo = metrics.bbox.min;
    let hi = metrics.bbox.max;
    for (got, want) in lo
        .iter()
        .chain(hi.iter())
        .zip([-50.0, -20.0, 0.0, 50.0, 20.0, 30.0])
    {
        assert!((got - want).abs() <= 1e-4, "bbox {lo:?}..{hi:?}");
    }
    OcctKernel.volume(m.result()).unwrap()
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

#[test]
fn wall_as_thick_as_the_spline_round_shells() {
    assert_rel(shelled_volume(&part(3.0)), 23455.36793365331);
}

#[test]
fn wall_thinner_than_the_spline_round_shells_with_an_inner_round() {
    assert_rel(shelled_volume(&part(2.0)), 16113.263625667605);
}

/// Guard: a wall thicker than half the part's width still fails with the shell error and
/// returns nothing.
#[test]
fn too_thick_wall_still_fails() {
    let text = err(&part(25.0)).to_string();
    assert!(text.contains("`shell` in `result` failed"), "{text}");
    assert!(text.contains("Nothing was changed"), "{text}");
}
