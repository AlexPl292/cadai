//! T306 acceptance checks: shell of a part whose dome (a sphere face) holds the sphere's pole,
//! with a planar side face open (ModelMania 2004 phase 2, reduced).
//!
//! Provenance of expected values (t = 4): q = box x −50..50, y 0..100, z 0..60 ∩ ball R240
//! about (0, cy, −200). The cavity is the erosion of q from its closed faces (sides, front,
//! dome, and the bottom when it is closed): box x ±46, y 4..100, z ≥ z0 ∩ (ball R236 ∪ W).
//! For cy = 50 the dome slopes down to the open back, so W is the wedge next to the back edge
//! C (circle y = 100 on the sphere, radius rc = √(240² − 50²)): the points inside the cone
//! from the centre through C (their nearest sphere point lies past y = 100), inside R240 and
//! at least 4 from C. For cy = 100 the dome meets the back at 90° and W is empty.
//! - build123d of boxes, spheres, a cone and a torus (r = 4 around C), no `offset`,
//!   `oracle/measure.py` (shell = V(q) − V(cavity)):
//!   s1 bottom + back open (z0 = 0): 74869.98775272204, bbox z max 40;
//!   s1 back open (z0 = 4): 110197.98774175369; guard cy = 100, bottom + back open:
//!   65315.858115882074.
//! - Cross-check: in cylindrical coordinates (ρ, ψ, y) about the line x = 0, z = −200 the
//!   sphere, cone and torus are axisymmetric; V = ∫ dy ∫ 2ψmax(ρ)·ρ dρ with ψmax from
//!   |x| ≤ 46 and z ≥ z0 (scipy quad): 74869.9877061107, 110197.98770611064,
//!   65315.85816882129 (wedge 2.36457; build123d 2.36465).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

fn q(cy: f64) -> String {
    format!("q = box(100, 100, 60).move(-50, 0, 0) & sphere(240).move(0, {cy}, -200)\n")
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

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

#[test]
fn dome_with_pole_shells_with_bottom_and_back_open() {
    let src = format!(
        "{}result = shell(q, q.faces(\"<Z\") + q.faces(\">Y\"), 4)\n",
        q(50.0)
    );
    let (v, lo, hi) = measure(&src);
    assert_rel(v, 74869.98775272204);
    for (got, want) in lo.iter().zip([-50.0, 0.0, 0.0]) {
        assert_near(*got, want);
    }
    for (got, want) in hi.iter().zip([50.0, 100.0, 40.0]) {
        assert_near(*got, want);
    }
}

#[test]
fn dome_with_pole_shells_with_only_the_back_open() {
    let src = format!("{}result = shell(q, q.faces(\">Y\"), 4)\n", q(50.0));
    let (v, _, _) = measure(&src);
    assert_rel(v, 110197.98774175369);
}

/// Guard: the dome meets the back at 90° (pole on the back edge); this shell already works.
#[test]
fn dome_square_to_the_back_keeps_its_shell() {
    let src = format!(
        "{}result = shell(q, q.faces(\"<Z\") + q.faces(\">Y\"), 4)\n",
        q(100.0)
    );
    let (v, _, _) = measure(&src);
    assert_rel(v, 65315.858115882074);
}

/// Guard: a wall too thick for the dome part still fails with the shell error.
#[test]
fn too_thick_wall_on_the_dome_still_fails() {
    let e = err(&format!(
        "{}result = shell(q, q.faces(\"<Z\") + q.faces(\">Y\"), 60)\n",
        q(50.0)
    ));
    let text = e.to_string();
    assert!(text.contains("failed with the open 2 faces"), "{text}");
}
