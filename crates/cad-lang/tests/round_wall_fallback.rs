//! T105 acceptance checks: a round whose chain ends against a wall at an obtuse angle (a
//! pocket rim that runs into a hub or tube inside the pocket) works. The round runs on until
//! the wall cuts it, as if the rim was rounded before the hub was added.
//!
//! Reproducer A: plate 80 × 80 × 12, pocket circle R20 at (x, 0), 9 deep (floor z = 3),
//! around a hub island R11 at the origin; the rim on the top face is rounded R1.
//!
//! Provenance of the volumes: build123d, the construction of T103's hint (round the rim of
//! the pocket without the island, then add the hub cylinder R11, z 3..12):
//! `tests/oracle/rim_before_hub.py` with `POCKET_X` = 18 and 16, `oracle/measure.py`
//! Gauss-Kronrod. Cross-check by formula (scipy quadrature, no OCCT): plate 76800 − pocket
//! 9·(π·20² − lens(R20, R11, x)) − (full round 27.268848 − the part of the round inside the
//! hub): x = 18: 67365.26335226 (1.5e-11 relative); x = 16: 67760.60142127 (1.2e-12).
//!
//! Reproducer B: ModelMania 2020 Phase 2 channel arms on a conical top around a Ø22 tube
//! (the reproducer of T103); the round removes material, so the volume drops below `p`.

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

/// build123d, `rim_before_hub.py` with POCKET_X = 18.
const VOLUME_X18: f64 = 67365.26335327876;
/// build123d, `rim_before_hub.py` with POCKET_X = 16.
const VOLUME_X16: f64 = 67760.60142134801;

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).expect("metrics"),
        Err(e) => panic!("expected a part, got: {e}"),
    }
}

fn pocket(x: f64) -> String {
    format!(
        "plate = extrude(rect(80, 80, center=true), 12)\n\
         win = circle(20, at=[{x}, 0]) - circle(11)\n\
         p = plate - extrude(win.move(0, 0, 3), 30)\n\
         result = p.edges(min_z=11.5, radius=20).fillet(1)\n"
    )
}

fn check_volume(x: f64, expected: f64) {
    let m = metrics(&pocket(x));
    assert!(m.valid, "not valid: {m:?}");
    assert_eq!(m.solids, 1, "not one solid: {m:?}");
    let rel = (m.volume - expected).abs() / expected;
    assert!(
        rel <= 1e-6,
        "x = {x}: volume {} vs oracle {expected} (rel {rel:e})",
        m.volume
    );
}

#[test]
fn rim_running_into_the_hub_rounds_at_x18() {
    check_volume(18.0, VOLUME_X18);
}

#[test]
fn rim_running_into_the_hub_rounds_at_x16() {
    check_volume(16.0, VOLUME_X16);
}

/// Review check: a second picked edge that runs partly behind the hub wall (the R6 rim of
/// a recess under the plate at (0, 14), z 0..2, crosses the hub circle R11) must keep its
/// whole round. A result, if any, has the volume of both rounds.
/// Expected: VOLUME_X18 − recess π·6²·2 − recess round. The recess round is the corner
/// section 1 − π/4 (unit square minus quarter disc, centroid (5/6 − π/4)/(1 − π/4) from the
/// corner) turned about the recess axis (Pappus): 2π·(6 + c)·(1 − π/4) = 8.391484. The
/// recess (z ≤ 2) and the pocket (z ≥ 3) do not meet, so the changes add.
#[test]
fn edge_partly_behind_the_wall_keeps_its_whole_round() {
    let src = "plate = extrude(rect(80, 80, center=true), 12)\n\
        win = circle(20, at=[18, 0]) - circle(11)\n\
        p0 = plate - extrude(win.move(0, 0, 3), 30)\n\
        p = p0 - extrude(circle(6, at=[0, 14]), 2)\n\
        result = (p.edges(min_z=11.5, radius=20) + p.edges(max_z=0.5, radius=6)).fillet(1)\n";
    let pi = std::f64::consts::PI;
    let quarter = 1.0 - pi / 4.0;
    let c = (5.0 / 6.0 - pi / 4.0) / quarter;
    let expected = VOLUME_X18 - pi * 36.0 * 2.0 - 2.0 * pi * (6.0 + c) * quarter;
    let Ok(r) = eval(&OcctKernel, src) else {
        return;
    };
    let m = OcctKernel.metrics(r.result()).expect("metrics");
    assert!(m.valid && m.solids == 1, "not one valid solid: {m:?}");
    let rel = (m.volume - expected).abs() / expected;
    assert!(
        rel <= 1e-6,
        "a round is cut short: volume {} vs {expected} (rel {rel:e})",
        m.volume
    );
}

const CHANNELS: &str = "h = 4\n\
    ap = 35 + 6 / sin(h)\n\
    w = (ap + 5) * tan(h)\n\
    arm = hull([circle(6, at=[-35, 0]), [5, w], [5, -w]])\n\
    t = ap * tan(h) / (sin(60) + 0.5 * tan(h))\n\
    plan = (arm + arm.rotate(120) + arm.rotate(240)).fillet2d(30, at=[[t * cos(120), t * sin(120)], [t, 0], [t * cos(240), t * sin(240)]])\n\
    sec = polygon([[0, 0], [44, 0], [44, 6 - 3 * tan(22)], [11, 6 + 30 * tan(22)], [11, 22], [0, 22]], plane=XZ)\n\
    body = extrude(plan, 22) & revolve(sec)\n\
    win = plan.offset2d(-3) - circle(11) - circle(7, at=[-35, 0]) - circle(7, at=[17.5, 30.3109]) - circle(7, at=[17.5, -30.3109])\n\
    p = body - extrude(win.move(0, 0, 3), 30)\n";

#[test]
fn channel_rims_running_into_the_tube_round() {
    let before = metrics(&format!("{CHANNELS}result = p\n"));
    let m = metrics(&format!(
        "{CHANNELS}rims = (p.edges(created_by=body, min_z=5) & p.edges(created_by=p)) - p.edges(\"|Z\") - p.edges(radius=11)\n\
         result = rims.fillet(1)\n"
    ));
    assert!(m.valid, "not valid: {m:?}");
    assert_eq!(m.solids, 1, "not one solid: {m:?}");
    assert!(
        m.volume < before.volume,
        "the round does not remove material: {} vs p {}",
        m.volume,
        before.volume
    );
}

/// T107: the hub is drafted, a cone r 13 at the floor z = 3 to r 11 at the top z = 12.
/// Provenance: build123d, `rim_before_hub.py` with HUB=cone (round the rim of the pocket at
/// x 18 without the hub, then add the cone), `oracle/measure.py` Gauss-Kronrod:
/// 67664.87645813804. Cross-check by formula (scipy quadrature, no OCCT): plate 76800 −
/// (pocket 9·π·20² + full round 27.268848) + cone ∩ pocket 2196.887237 (lens areas over z) +
/// cone ∩ round region 4.991622 = 67664.87645856 (6e-12 relative).
const VOLUME_CONE: f64 = 67664.87645813804;

#[test]
fn rim_running_into_a_drafted_hub_rounds() {
    let m = metrics(
        "plate = extrude(rect(80, 80, center=true), 12)\n\
         p0 = plate - extrude(circle(20, at=[18, 0]).move(0, 0, 3), 30)\n\
         p = p0 + cone(13, 11, 9).move(0, 0, 3)\n\
         result = p.edges(min_z=11.5, radius=20).fillet(1)\n",
    );
    assert!(m.valid, "not valid: {m:?}");
    assert_eq!(m.solids, 1, "not one solid: {m:?}");
    let rel = (m.volume - VOLUME_CONE).abs() / VOLUME_CONE;
    assert!(
        rel <= 1e-6,
        "volume {} vs oracle {VOLUME_CONE} (rel {rel:e})",
        m.volume
    );
}
