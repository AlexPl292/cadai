//! T274 acceptance checks: the joined-wall rim round of T272/T273 (round the rim on the part
//! without the ring, then join the ring) when the earlier round on the part only worked
//! through the boss-ring round of `fillet` (the plate sides run tangent into the hub wall).
//! Reduced from ModelMania 2008 phase 2 (bench run 2026-12-26-0021, session
//! `cadai-job-78716-6`): a hub, a bar plate that is the hull of the hub circle and a ring
//! segment, the thicker ring segment, a through cutout whose side lies on the ring's inner
//! wall, an R4 round `f1` where the plate meets the hub, then the R2 rim round on `f1`.
//!
//! Provenance (issue #274):
//! - `V_F1`: the part with its hub rounds, before the rim round. build123d builds it with the
//!   hub rounds as solids of revolution (`tests/oracle/joined_wall_boss_round.py`, as
//!   `boss_ring_round.py`), measured with `oracle/measure.py`: 101809.7343731625 (cutout end
//!   x0 = 30) and 99729.73437327654 (x0 = 23.5). Cross-checks: the part without the hub
//!   rounds is 101366.62903 and 99286.62903 (= 101366.62903 − 6.5·40·8, the shorter cutout);
//!   the two hub rounds add 2 · ∫_R^{R+r} 2(φ − acos(R/ρ)) ρ h(ρ) dρ = 2 · 221.55277 =
//!   443.10555 (R = 17.5, r = 4, h(ρ) = r − √(r² − (R + r − ρ)²), φ = 30° + acos(5.5/100) the
//!   angle of the plate side's tangent point on the hub; scipy `quad`, error 4e-9), which is
//!   the oracle's difference 101809.73437 − 101366.62903.
//! - The R2 rim round removes (1 − π/4)·2² = 0.85841 mm³ per mm of rim: 153.56 mm for x0 = 30
//!   (as in `joined_wall_after_round.rs`, the same cutout) → 131.8, 166.56 mm for x0 = 23.5
//!   (two sides 6.5 longer) → 143.0. Ranges as there: −(c + 13.2) … −(c − 16.8).
//! - x0 = 23.5 = 17.5 + 4 + 2: the rim round on the cutout end touches the hub round, as in
//!   the 2008 drawing (the cutout ends 6 from the hub).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError, Model};

/// The program with the cutout's end near the hub at `x0` and a rim round of radius `r`.
fn program(x0: f64, r: f64) -> String {
    let w = 88.0 - x0;
    let c = (88.0 + x0) / 2.0;
    format!(
        "t1 = -30\n\
         t2 = 30\n\
         ring_p = polyline([[88 * cos(t1), 88 * sin(t1)], radius_arc([88 * cos(t2), 88 * sin(t2)], 88), radius_arc([112 * cos(t2), 112 * sin(t2)], -12), radius_arc([112 * cos(t1), 112 * sin(t1)], -112), radius_arc([88 * cos(t1), 88 * sin(t1)], -12)])\n\
         hub = cylinder(17.5, 24).move(0, 0, -8)\n\
         frame = extrude(hull([circle(17.5), ring_p]), 8)\n\
         ring = extrude(ring_p, 16).move(0, 0, -4)\n\
         cut_p = fillet2d(circle(88) & rect({w}, 40, at=[{c}, 0]), 2, at=[[sqrt(88 ^ 2 - 400), -20], [sqrt(88 ^ 2 - 400), 20]])\n\
         cutout = extrude(cut_p, 20).move(0, 0, -5)\n\
         body = hub + frame + ring - cutout\n\
         f1 = body.edges(radius=17.5, min_z=-0.1, max_z=8.1).fillet(4)\n\
         result = (f1.edges(created_by=cutout, min_z=7.9, max_z=8.1) - f1.edges(radius=88)).fillet({r})\n"
    )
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

/// One valid solid whose volume is `v_f1 − rim − 13.2 … v_f1 − rim + 16.8`, and a note that
/// says the ring was joined after the rim round.
fn check(x0: f64, v_f1: f64, rim: f64) {
    let src = program(x0, 2.0);
    let m = model(&src);
    let k = OcctKernel;
    let s = m.result();
    assert!(k.is_valid(s).unwrap(), "valid");
    assert_eq!(k.solids(s).unwrap().len(), 1, "one solid");
    let v = k.volume(s).unwrap();
    let base = v_f1 - rim;
    assert!(
        (base - 13.2..=base + 16.8).contains(&v),
        "volume {v} not in {} .. {}",
        base - 13.2,
        base + 16.8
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
fn rim_round_after_a_boss_ring_round_joins_the_ring_later() {
    check(30.0, 101809.7343731625, 131.8);
}

#[test]
fn rim_round_that_touches_the_boss_ring_round_joins_the_ring_later() {
    check(23.5, 99729.73437327654, 143.0);
}

/// R10 is more than the plate thickness 8: no order works. The error names the ring, whose
/// inner wall the rim runs into, and not the bar plate `frame`, whose side runs tangent into
/// the ring's round end farther along the rim's tangent chain.
#[test]
fn no_order_names_the_ring_not_the_bar_plate() {
    let e = err(&program(30.0, 10.0));
    let text = format!("{e}");
    assert!(text.contains("tangent junction"), "junction: {e}");
    assert!(text.contains("wall of `ring`"), "names the ring wall: {e}");
    assert!(
        text.contains("then join `ring`"),
        "names the order with the ring: {e}"
    );
    assert!(!text.contains("wall of `frame`"), "not the bar plate: {e}");
    assert!(!text.contains("hull circle"), "no hull-circle recipe: {e}");
}
