//! T103 acceptance checks: a fillet whose round must end against a wall that meets the
//! rounded edge's wall at an obtuse angle (a pocket rim that runs into a hub inside the
//! pocket) fails in OCCT at every radius. The error names that wall and the way that
//! works: round the edges before the wall exists, then add its solid back.
//!
//! The kernel rounds such rims itself when it can rebuild the part without the wall (T105,
//! `round_wall_fallback.rs`). The error checks here use walls it cannot handle:
//! - a spherical hub: the sphere centred at (0, 0, 3) with radius sqrt(11² + 9²) =
//!   sqrt(202) = 14.212670, cut to z 3..12, in a pocket circle R20 at (18, 0). At z = 12 the
//!   hub is the circle R11, so the rim ends where the circles (x − 18)² + y² = 400 and
//!   x² + y² = 121 meet: x = (121 − 400 + 324) / 36 = 1.25, y = ±sqrt(121 − 1.25²) =
//!   ±10.928746, z = 12.
//! - a cylinder hub R11 in a rounded rectangular pocket whose whole side x = −2 lies inside
//!   the hub: without the hub the part has no face for that side.
//!
//! Reproducer A: plate 80 × 80 × 12, pocket circle R20 at (18, 0), 9 deep, around a hub
//! island R11 at the origin.
//!
//! Provenance of the volume of the way that works (round the rim of the pocket without the
//! island, then add the hub cylinder R11, z 3..12): build123d, the same construction
//! (`tests/oracle/rim_before_hub.py`, `oracle/measure.py` Gauss-Kronrod:
//! 67365.26335327876). Cross-check by formula (scipy quadrature, no OCCT): plate
//! 76800 − pocket π·20²·9 + 9 × lens(R20, R11, d 18) − full round 27.268848 (corner
//! section (1 − π/4) turned about the pocket axis) + the part of the round inside the hub
//! 4.967668 = 67365.26335226 (1.5e-11 relative).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const PLATE: &str = "plate = extrude(rect(80, 80, center=true), 12)\n";

const WAY_OUT_VOLUME: f64 = 67365.26335327876;

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

/// Points written as `(x, y, z)` in `text`.
fn points(text: &str) -> Vec<[f64; 3]> {
    text.split('(')
        .skip(1)
        .filter_map(|s| {
            let inner = s.split(')').next()?;
            let v: Vec<f64> = inner
                .split(',')
                .map(|p| p.trim().parse::<f64>())
                .collect::<Result<_, _>>()
                .ok()?;
            (v.len() == 3).then(|| [v[0], v[1], v[2]])
        })
        .collect()
}

fn pocket(d: f64) -> String {
    format!(
        "{PLATE}win = circle(20, at=[{d}, 0]) - circle(11)\n\
         p = plate - extrude(win.move(0, 0, 3), 30)\n\
         result = p.edges(min_z=11.5, radius=20).fillet(1)\n"
    )
}

#[test]
fn round_ending_against_the_hub_wall_names_the_wall() {
    let src = format!(
        "{PLATE}p0 = plate - extrude(circle(20, at=[18, 0]).move(0, 0, 3), 30)\n\
         hub = sphere(14.212670403551895).move(0, 0, 3) & box(40, 40, 9, center=true).move(0, 0, 7.5)\n\
         p = p0 + hub\n\
         result = p.edges(min_z=11.5, radius=20).fillet(1)\n"
    );
    let e = err(&src);
    assert!(
        e.message.contains("`fillet`") && e.message.contains("result"),
        "error not at the fillet statement: {e}"
    );
    let text = format!("{} {}", e.message, e.hint);
    assert!(e.message.contains("sphere"), "wall type not named: {e}");
    let found = points(&e.message);
    for y in [10.928746, -10.928746] {
        assert!(
            found.iter().any(|p| (p[0] - 1.25).abs() <= 0.05
                && (p[1] - y).abs() <= 0.05
                && (p[2] - 12.0).abs() <= 0.05),
            "end point (1.25, {y}, 12) not named: {e}"
        );
    }
    assert!(
        !text.contains("smaller radius") && !text.contains("Change the radius"),
        "the radius is not the cause, but the error points at it: {e}"
    );
    assert!(
        e.hint.contains("before") && e.hint.contains("add"),
        "hint does not say to round before the wall exists and add it back: {e}"
    );
}

#[test]
fn rounding_before_the_hub_is_added_works() {
    let src = format!(
        "{PLATE}p0 = plate - extrude(circle(20, at=[18, 0]).move(0, 0, 3), 30)\n\
         o = p0.edges(min_z=11.5, radius=20).fillet(1)\n\
         result = o + cylinder(11, 9).move(0, 0, 3)\n"
    );
    let m = match eval(&OcctKernel, &src) {
        Ok(m) => OcctKernel.metrics(m.result()).expect("metrics"),
        Err(e) => panic!("the way of the hint fails: {e}"),
    };
    assert!(m.valid, "not valid: {m:?}");
    assert_eq!(m.solids, 1, "not one solid: {m:?}");
    let rel = (m.volume - WAY_OUT_VOLUME).abs() / WAY_OUT_VOLUME;
    assert!(
        rel <= 1e-6,
        "volume {} vs oracle {WAY_OUT_VOLUME} (rel {rel:e})",
        m.volume
    );
}

#[test]
fn rims_of_a_pocket_whose_side_lies_inside_the_hub_name_the_hub_wall() {
    let src = format!(
        "{PLATE}p0 = plate - extrude(rect(40, 30, center=true).fillet2d(5).move(18, 0, 3), 30)\n\
         p = p0 + cylinder(11, 9).move(0, 0, 3)\n\
         result = p.edges(created_by=p0, min_z=11.5).fillet(1)\n"
    );
    let e = err(&src);
    let text = format!("{} {}", e.message, e.hint);
    assert!(e.message.contains("cylinder"), "wall type not named: {e}");
    assert!(
        e.message.contains("radius 11") || e.message.contains("r 11"),
        "tube wall radius 11 not named: {e}"
    );
    assert!(
        !text.contains("smaller radius"),
        "the radius is not the cause, but the error points at it: {e}"
    );
}

#[test]
fn rim_meeting_the_hub_at_an_acute_angle_still_rounds() {
    let r = match eval(&OcctKernel, &pocket(26.0)) {
        Ok(r) => r,
        Err(e) => panic!("the acute case should round: {e}"),
    };
    let m = OcctKernel.metrics(r.result()).expect("metrics");
    assert!(m.valid && m.solids == 1, "not one valid solid: {m:?}");
}
