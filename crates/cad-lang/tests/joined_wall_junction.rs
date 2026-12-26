//! T272 acceptance checks: a rim round of a through cutout whose side lies on the inner wall
//! of a ring joined before the cut (ModelMania 2008 phase 2, bench run 2026-12-26-0021). The
//! convex rim runs tangentially into the concave step where the plate meets the ring wall,
//! and OCCT's fillet fails there at every radius. `fillet` rounds the rim on the part
//! without the ring, then joins the ring (and rounds the step edges on that result).
//!
//! Provenance (analytic, issue #272):
//! - V0, the unrounded part: plate π·120²·8; ring outside the plate π·(112² − 88²)·8;
//!   cutout area ∫₋₂₀²⁰ (√(88² − y²) − 30) dy = 20·√7344 + 7744·asin(20/88) − 1200, less
//!   two R2 corner blends r²(cot(θ/2) − (π − θ)/2) with the profile's interior angle
//!   θ = acos(−20/88) at the corner (line y = ±20 against the R88 arc), times 8. V0 ≈
//!   464241.3.
//! - A convex R2 round removes (1 − π/4)·2² mm² per mm of edge: the five rim edges are
//!   153.56 long, ≈ −131.8. Ranges V0 − 145 … V0 − 115 (the corner patches and the round
//!   ends change it by a few mm³).
//! - A concave R2 round on the step adds (1 − π/4)·2² at centroid radius 88 − 0.4467
//!   (Pappus) over 515.809 / 88 rad: ≈ +440.5. Rim + step V0 + 308.7, range V0 + 280 …
//!   V0 + 340.

use cad_kernel::{GeomKind, Kernel, OcctKernel, SubShape};
use cad_lang::{eval, LangError, Model};

const HEAD: &str = "plate = cylinder(120, 8)\n\
     ring = extrude(circle(112) - circle(88), 16).move(0, 0, -4)\n\
     cut_p = fillet2d(circle(88) & rect(60, 40, at=[60, 0]), 2, at=[[sqrt(88 ^ 2 - 400), -20], [sqrt(88 ^ 2 - 400), 20]])\n\
     cutout = extrude(cut_p, 20).move(0, 0, -5)\n";

const RIM: &str = "(body.edges(created_by=cutout, min_z=7.9, max_z=8.1) - body.edges(radius=88))";
const RIM_AND_STEP: &str = "body.edges(created_by=cutout, min_z=7.9, max_z=8.1)";

fn program(body: &str, select: &str) -> String {
    format!("{HEAD}{body}\nresult = {select}.fillet(2)\n")
}

/// The rim round with radius 10: more than the plate's thickness of 8, so it fails on the
/// part without the ring too, and no order works.
fn program_r10(body: &str) -> String {
    format!("{HEAD}{body}\nresult = {RIM}.fillet(10)\n")
}

const BODY: &str = "body = plate + ring - cutout";

/// The unrounded part (analytic, see the module comment).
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

/// The volume of the single valid solid of `m`.
fn solid_volume(m: &Model<<OcctKernel as Kernel>::Shape>) -> f64 {
    let k = OcctKernel;
    let s = m.result();
    assert!(k.is_valid(s).unwrap(), "valid");
    assert_eq!(k.solids(s).unwrap().len(), 1, "one solid");
    k.volume(s).unwrap()
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// Distance from `p` to the box of `f`.
fn to_bbox(f: &SubShape, p: [f64; 3]) -> f64 {
    (0..3)
        .map(|i| {
            let d = (f.bbox.min[i] - p[i]).max(p[i] - f.bbox.max[i]).max(0.0);
            d * d
        })
        .sum::<f64>()
        .sqrt()
}

#[test]
fn the_rim_rounds_on_the_part_without_the_ring() {
    let m = model(&program(BODY, RIM));
    let v = solid_volume(&m);
    let v0 = v0();
    assert!(
        (v0 - 145.0..=v0 - 115.0).contains(&v),
        "volume {v}, V0 {v0}: expected V0 − 145 … V0 − 115"
    );
    // Radius-2 round faces of `result` along the rim: on the 40 line (30, 0, 8), on both 54
    // lines, and at both R2 corners (corner centre (√(86² − 18²), ±18): 2 from the line
    // y = ±20 and 2 inside the R88 arc).
    let faces = OcctKernel.faces(m.result()).unwrap();
    let rounds: Vec<&SubShape> = faces
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "result"))
        .filter(|f| {
            f.kind == GeomKind::Torus
                || (f.kind == GeomKind::Cylinder
                    && f.radius.is_some_and(|r| (r - 2.0).abs() < 1e-6))
        })
        .collect();
    let cx = (86.0_f64 * 86.0 - 18.0 * 18.0).sqrt();
    for p in [
        [30.0, 0.0, 8.0],
        [50.0, 20.0, 8.0],
        [50.0, -20.0, 8.0],
        [cx, 18.0, 8.0],
        [cx, -18.0, 8.0],
    ] {
        assert!(
            rounds.iter().any(|f| to_bbox(f, p) <= 2.1),
            "no radius-2 round face of `result` near {p:?}; rounds: {:?}",
            rounds.iter().map(|f| (f.kind, f.bbox)).collect::<Vec<_>>()
        );
    }
}

#[test]
fn rim_and_step_round_in_one_call() {
    let m = model(&program(BODY, RIM_AND_STEP));
    let v = solid_volume(&m);
    let v0 = v0();
    assert!(
        (v0 + 280.0..=v0 + 340.0).contains(&v),
        "volume {v}, V0 {v0}: expected V0 + 280 … V0 + 340"
    );
}

#[test]
fn the_note_says_the_ring_was_joined_after_the_round() {
    for select in [RIM, RIM_AND_STEP] {
        let m = model(&program(BODY, select));
        assert!(
            m.notes
                .iter()
                .any(|n| n.contains("without `ring`") && n.contains("joined")),
            "a note names the order for {select}: {:?}",
            m.notes
        );
    }
}

/// A second cut `notch` through the ring after the join, and a radius that no order makes
/// work. The error names the ring and the order, not the hull circle of a boss.
#[test]
fn a_cut_through_the_ring_too_keeps_an_error_that_names_the_ring() {
    let src = program_r10(
        "notch = box(10, 10, 30, center=true).move(-110, 0, 0)\n\
         body = plate + ring - cutout - notch",
    );
    let e = err(&src);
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
    assert!(!text.contains("hull circle"), "no hull-circle recipe: {e}");
}

/// Review check: the ring joined in a statement of its own (`frame = plate + ring`). The
/// recipe's part without the ring must not be `frame`, which still holds the ring.
#[test]
fn the_recipe_part_without_the_ring_does_not_name_a_shape_that_holds_it() {
    let src = program_r10(
        "notch = box(10, 10, 30, center=true).move(-110, 0, 0)\n\
         frame = plate + ring\n\
         body = frame - cutout - notch",
    );
    let e = err(&src);
    assert!(e.hint.contains("without `ring`"), "names the order: {e}");
    assert!(
        !e.hint.contains("frame"),
        "the part without the ring is not `frame`: {e}"
    );
    assert!(
        e.hint.contains("plate - cutout - notch"),
        "spells it from `plate`: {e}"
    );
}
