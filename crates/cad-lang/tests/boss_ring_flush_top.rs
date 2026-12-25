//! T267 acceptance checks: the boss-ring round (a concave round where the plate sides run
//! tangent into a boss wall, made as a ring about the boss axis clipped to the plate's plane
//! face) also works when another boss's top is flush with the plate top, so that boss's
//! circle is part of the plane face's outline (ModelMania 2013 phase 2, bench run
//! 2026-12-25-1132).
//!
//! Provenance:
//! - Upper bound of the added volume: a full concave R1.5 ring about the R10 boss, by
//!   Pappus: the corner section 1.5²(1 − π/4) times the path 2π·(10 + c) of its centroid,
//!   c = 1.5·(10 − 3π)/(3·(4 − π)) its distance from the corner along each face.
//! - Relational checks: the ring lies on the same plate top and the same left boss in every
//!   variant; the other bosses stand 70 mm and more away and do not reach the ring. So the
//!   added volume equals the one of the same fillet on the body without the lower-right
//!   boss (which the ring fallback already rounds), within 1e-6 relative. No value is taken
//!   from cadai alone: both sides of each comparison are cadai results that must agree.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, Model};

type M = Model<<OcctKernel as Kernel>::Shape>;

const OUTLINE: &str = "outline = polyline([[-67.93498, -9.78446], radius_arc([13.84279, -41.78446], -80), radius_arc([30.61415, -30.92098], 10), radius_arc([19.90547, 1.94223], -80), radius_arc([-9.71429, 17.48235], 20), radius_arc([-67.61905, 9.71242], -80), radius_arc([-67.93498, -9.78446], 10, large=true)])\n\
plate = extrude(outline, 12)\n";

const FILLET: &str =
    "result = body.edges(concave=true, min_z=11.9, max_z=12.1, max_x=-55).fillet(1.5)\n";

/// The program: plate, left boss, big boss moved by `big`, and the lower-right boss (if
/// any) moved by `lower`.
fn program(big: &str, lower: Option<&str>) -> String {
    let lower = lower
        .map(|m| format!(" + cylinder(10, 20).move({m})"))
        .unwrap_or_default();
    format!(
        "{OUTLINE}body = plate + cylinder(10, 20).move(-70, 0, 0) + cylinder(20, 20){big}{lower}\n{FILLET}"
    )
}

fn model(src: &str) -> M {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected a solid for {src:?}, got: {e}"),
    }
}

/// The volume the fillet added: the single valid result solid minus `body`.
fn added(m: &M) -> f64 {
    let k = OcctKernel;
    let s = m.result();
    assert!(k.is_valid(s).unwrap(), "valid");
    assert_eq!(k.solids(s).unwrap().len(), 1, "one solid");
    let body = &m.parts.iter().find(|(n, _)| n == "body").unwrap().1;
    k.volume(s).unwrap() - k.volume(body).unwrap()
}

fn assert_ring_note(m: &M) {
    assert!(
        m.notes
            .iter()
            .any(|n| n.contains("ring about the boss axis")
                || n.contains("rings about the boss axis")),
        "notes: {:?}",
        m.notes
    );
}

fn assert_close(v: f64, expected: f64, rel: f64) {
    assert!(
        (v - expected).abs() <= rel * expected.abs(),
        "added volume {v} vs {expected} (rel {})",
        (v - expected).abs() / expected.abs()
    );
}

/// The added volume of the fillet on the body without the lower-right boss.
fn reference() -> f64 {
    let m = model(&program("", None));
    assert_ring_note(&m);
    added(&m)
}

/// Pappus: a full concave R1.5 ring about the R10 boss.
fn full_ring() -> f64 {
    use std::f64::consts::PI;
    let r: f64 = 1.5;
    let c = r * (10.0 - 3.0 * PI) / (3.0 * (4.0 - PI));
    2.0 * PI * (10.0 + c) * r * r * (1.0 - PI / 4.0)
}

#[test]
fn reproducer_x_rounds_as_a_ring() {
    let m = model(&program("", Some("22, -36, -8")));
    assert_ring_note(&m);
    let v = added(&m);
    assert!(
        v > 0.0 && v < full_ring(),
        "added {v}, full ring {}",
        full_ring()
    );
}

#[test]
fn reproducer_x_adds_the_same_ring_as_without_the_lower_boss() {
    let m = model(&program("", Some("22, -36, -8")));
    assert_close(added(&m), reference(), 1e-6);
}

#[test]
fn session_case_with_the_big_boss_lowered_adds_the_same_ring() {
    let m = model(&program(".move(0, 0, -4)", Some("22, -36, -8")));
    assert_ring_note(&m);
    assert_close(added(&m), reference(), 1e-6);
}
