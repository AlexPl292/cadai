//! T307 acceptance checks: shell of a dome (box ∩ sphere) with a boss whose walls are drafted
//! and whose top slopes, with the bottom (and back) open (ModelMania 2004 phase 2, reduced).
//! The boolean leaves the circle where the drafted left wall meets the sphere with a parameter
//! range a whole period past [0, 2π); the offset then fails to build the round along it
//! ("Geom_BSplineSurface: Weights values too small").
//!
//! Provenance of expected values (t = 4): p = D ∪ Bo, D = box x −62.5..62.5, y 0..100, z 0..60
//! ∩ ball R240 about C = (0, 100, −200); Bo = the prism over (−36, 100), (−18, 30), (0, 30),
//! (0, 100) with its left and front walls tilted 15° inward about z = 0, cut by the plane
//! z = 20 + (100 − y)·tan 20°. The shell is the points of p within 4 of a closed face.
//! - build123d, no `offset`: p minus (in this order) a pipe of radius 4 around each of the four
//!   concave edges (the circles where the boss meets the sphere; tori by revolving), a ball of
//!   radius 4 at each of their ends, a slab ±4 along the normal over each closed plane face, and
//!   the layer R236..R244 about C minus the rays through the boss's part of the sphere (cones
//!   about the boss planes' normals). A point of p is never nearest to a convex edge or to an
//!   edge of an open face, so no other pipes. `oracle/measure.py` (Gauss-Kronrod) volumes,
//!   V(p) = 376340.1939570569:
//!   bottom + back open: 74928.4198800126; bottom open: 90629.3323820482.
//!   3000 random points under the boss: inside the cavity exactly when their distance to
//!   (z ≥ 0, y ≤ 100) ∖ p is at least 4.
//! - Cross-check without OCCT (numpy/scipy): the cavity is Ball(C, 236) ∩ box x ±58.5,
//!   y 4..100 (bottom + back open) or 4..96 (bottom open), z ≥ 0 (1D integral of the circular
//!   segment area: 301080.5276080478 / 285379.6151052692), plus the part outside R236, all
//!   under the boss: per column up to the first z at distance 4 from (z ≥ 0, y ≤ 100) ∖ p, the
//!   distance from the nearest points on every plane, line, circle and the sphere (adaptive
//!   Gauss-Kronrod in x and y): 331.2464088. V(p) = V(D) + the boss above the sphere
//!   = 376340.1945979. Shell 74928.4205811 and 90629.3330839 (≤ 1e-8 relative).
//! - bbox z max: the top plane meets the front wall y = 30 + z·tan 15° at
//!   z = (20 + 70·tan 20°) / (1 + tan 15°·tan 20°) = 41.43677312410308.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const PART: &str = "\
lower = box(400, 400, 200).move(-200, -200, -200).rotate(-20, axis=X, origin=[0, 0, 0]).move(0, 100, 20)
dome = box(125, 100, 60).move(-62.5, 0, 0) & sphere(240).move(0, 100, -200)
z = extrude(polygon([[-36, 100], [-18, 30], [0, 30], [0, 100]]), 60)
p = dome + (z.faces(\"%PLANE\", max_y=99, min_z=1, max_z=59, max_x=-1).draft(15, XY) & lower)
";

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

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

#[test]
fn dome_with_drafted_boss_shells_with_bottom_and_back_open() {
    let src = format!("{PART}result = shell(p, p.faces(\"<Z\") + p.faces(\">Y\"), 4)\n");
    let (v, lo, hi) = measure(&src);
    assert_rel(v, 74928.4198800126);
    for (got, want) in lo.iter().zip([-62.5, 0.0, 0.0]) {
        assert_near(*got, want);
    }
    for (got, want) in hi.iter().zip([62.5, 100.0, 41.43677312410308]) {
        assert_near(*got, want);
    }
}

#[test]
fn dome_with_drafted_boss_shells_with_the_bottom_open() {
    let src = format!("{PART}result = shell(p, p.faces(\"<Z\"), 4)\n");
    let (v, _, _) = measure(&src);
    assert_rel(v, 90629.3323820482);
}

/// Guard: a wall too thick for the part still fails with the shell error.
#[test]
fn too_thick_wall_on_the_drafted_boss_still_fails() {
    let e = err(&format!(
        "{PART}result = shell(p, p.faces(\"<Z\") + p.faces(\">Y\"), 60)\n"
    ));
    let text = e.to_string();
    assert!(text.contains("failed with the open 2 faces"), "{text}");
}
