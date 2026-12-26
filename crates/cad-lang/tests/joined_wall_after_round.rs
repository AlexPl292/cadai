//! T273 acceptance checks: the joined-wall rim round of T272 (round the rim on the part
//! without the ring, then join the ring) also when the part got an earlier round first, and
//! when a cut after the join also cuts the ring (ModelMania 2008 phase 2, bench run
//! 2026-12-26-0021, session `cadai-job-78716-6`).
//!
//! Provenance (analytic, issue #273):
//! - V0 = 464241.3, the unrounded part `plate + ring - cutout` (formula in
//!   `joined_wall_junction.rs`, repeated in `v0` below).
//! - The R2 rim round removes ≈ 131.8 ((1 − π/4)·2² per mm over 153.56 mm of rim; its ends
//!   change it by a few mm³): ranges −145 … −115.
//! - Each R1 convex round on the plate's two R120 circles removes (1 − π/4)·1² = 0.21460 mm²
//!   at centroid radius 120 − 0.2234 (Pappus): 161.50 each, 323.0 for both. The ring
//!   (r 88 … 112) does not reach them.
//! - The slot lies inside the ring annulus (r from 94 to √(106² + 15²) = 107.06) and runs
//!   through plate and ring (z −16 … 24 against −4 … 12): it removes 12·30·16 = 5760.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError, Model};

const HEAD: &str = "plate = cylinder(120, 8)\n\
     ring = extrude(circle(112) - circle(88), 16).move(0, 0, -4)\n\
     cut_p = fillet2d(circle(88) & rect(60, 40, at=[60, 0]), 2, at=[[sqrt(88 ^ 2 - 400), -20], [sqrt(88 ^ 2 - 400), 20]])\n\
     cutout = extrude(cut_p, 20).move(0, 0, -5)\n\
     slot = box(12, 30, 40, center=true).move(-100, 0, 4)\n";

/// The earlier R1 round on the plate's outer circles.
const R1: f64 = 323.0;
/// The slot through plate and ring.
const SLOT: f64 = 5760.0;

/// `body` as written, then the R1 round as `f1` when `earlier`, then the rim round of
/// radius `r` on the last part.
fn program(body: &str, earlier: bool, r: f64) -> String {
    let (round, part) = if earlier {
        ("f1 = body.edges(radius=120).fillet(1)\n", "f1")
    } else {
        ("", "body")
    };
    format!(
        "{HEAD}{body}\n{round}result = ({part}.edges(created_by=cutout, min_z=7.9, max_z=8.1) \
         - {part}.edges(radius=88)).fillet({r})\n"
    )
}

/// The unrounded part `plate + ring - cutout` (analytic, see the module comment).
fn v0() -> f64 {
    let pi = std::f64::consts::PI;
    let plate = pi * 120.0 * 120.0 * 8.0;
    let ring = pi * (112.0_f64 * 112.0 - 88.0 * 88.0) * 8.0;
    let raw = 20.0 * 7344.0_f64.sqrt() + 7744.0 * (20.0_f64 / 88.0).asin() - 1200.0;
    let theta = (-20.0_f64 / 88.0).acos();
    let blend = 4.0 * (1.0 / (theta / 2.0).tan() - (pi - theta) / 2.0);
    plate + ring - (raw - 2.0 * blend) * 8.0
}

fn model(src: &str) -> Model<<OcctKernel as Kernel>::Shape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected a solid for {src:?}, got: {e}"),
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// One valid solid whose volume is `V0 − less − 145 … V0 − less − 115` (the R2 rim round),
/// and a note that says the ring was joined after the round.
fn check(src: &str, less: f64) {
    let m = model(src);
    let k = OcctKernel;
    let s = m.result();
    assert!(k.is_valid(s).unwrap(), "valid");
    assert_eq!(k.solids(s).unwrap().len(), 1, "one solid");
    let v = k.volume(s).unwrap();
    let base = v0() - less;
    assert!(
        (base - 145.0..=base - 115.0).contains(&v),
        "volume {v}: expected {} … {}",
        base - 145.0,
        base - 115.0
    );
    assert!(
        m.notes
            .iter()
            .any(|n| n.contains("without `ring`") && n.contains("joined")),
        "a note names the order: {:?}",
        m.notes
    );
}

#[test]
fn the_rim_rounds_after_an_earlier_round() {
    check(&program("body = plate + ring - cutout", true, 2.0), R1);
}

#[test]
fn the_rim_rounds_when_a_later_cut_also_cuts_the_ring() {
    check(
        &program("body = plate + ring - cutout - slot", false, 2.0),
        SLOT,
    );
}

#[test]
fn the_rim_rounds_after_an_earlier_round_and_a_cut_through_the_ring() {
    check(
        &program("body = plate + ring - cutout - slot", true, 2.0),
        R1 + SLOT,
    );
}

/// No route works (R10 on a plate 8 thick fails on the part without the ring too): the
/// error names the ring and the order, with the earlier round, not the hull circle of a
/// boss.
#[test]
fn no_route_after_an_earlier_round_names_the_ring_and_the_order() {
    let e = err(&program("body = plate + ring - cutout", true, 10.0));
    let text = format!("{} {}", e.message, e.hint);
    assert!(text.contains("tangent junction"), "junction: {e}");
    assert!(
        text.contains("without `ring`"),
        "names the part without the ring: {e}"
    );
    assert!(
        text.contains("then join `ring`"),
        "names the join order: {e}"
    );
    assert!(text.contains("`f1`"), "names the earlier round: {e}");
    assert!(!text.contains("hull circle"), "no hull-circle recipe: {e}");
}

/// Review check: the rim round reuses the name of the earlier round (`f1 = ... f1 ...`).
/// The name of a statement does not change the part, so it rounds as with a new name.
#[test]
fn the_rim_rounds_when_it_reuses_the_earlier_rounds_name() {
    let src = format!(
        "{HEAD}body = plate + ring - cutout\n\
         f1 = body.edges(radius=120).fillet(1)\n\
         f1 = (f1.edges(created_by=cutout, min_z=7.9, max_z=8.1) - f1.edges(radius=88)).fillet(2)\n"
    );
    check(&src, R1);
}
