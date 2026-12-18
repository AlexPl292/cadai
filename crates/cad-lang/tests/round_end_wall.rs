//! T103 acceptance checks: a fillet whose round must end against a wall that meets the
//! rounded edge's wall at an obtuse angle (a pocket rim that runs into a hub inside the
//! pocket) fails in OCCT at every radius. The error names that wall and the way that
//! works: round the edges before the wall exists, then add its solid back.
//!
//! Reproducer A: plate 80 × 80 × 12, pocket circle R20 at (18, 0), 9 deep, around a hub
//! island R11 at the origin. The rim (R20 circle on the top face) ends where the circles
//! (x − 18)² + y² = 400 and x² + y² = 121 meet: x = (121 − 400 + 324) / 36 = 1.25,
//! y = ±sqrt(121 − 1.25²) = ±10.928746, z = 12.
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
    let e = err(&pocket(18.0));
    assert!(
        e.message.contains("`fillet`") && e.message.contains("result"),
        "error not at the fillet statement: {e}"
    );
    let text = format!("{} {}", e.message, e.hint);
    assert!(e.message.contains("cylinder"), "wall type not named: {e}");
    assert!(
        e.message.contains("radius 11") || e.message.contains("r 11"),
        "wall radius 11 not named: {e}"
    );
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
fn channel_rims_on_a_conical_top_name_the_tube_wall() {
    let src = "h = 4\n\
        ap = 35 + 6 / sin(h)\n\
        w = (ap + 5) * tan(h)\n\
        arm = hull([circle(6, at=[-35, 0]), [5, w], [5, -w]])\n\
        t = ap * tan(h) / (sin(60) + 0.5 * tan(h))\n\
        plan = (arm + arm.rotate(120) + arm.rotate(240)).fillet2d(30, at=[[t * cos(120), t * sin(120)], [t, 0], [t * cos(240), t * sin(240)]])\n\
        sec = polygon([[0, 0], [44, 0], [44, 6 - 3 * tan(22)], [11, 6 + 30 * tan(22)], [11, 22], [0, 22]], plane=XZ)\n\
        body = extrude(plan, 22) & revolve(sec)\n\
        win = plan.offset2d(-3) - circle(11) - circle(7, at=[-35, 0]) - circle(7, at=[17.5, 30.3109]) - circle(7, at=[17.5, -30.3109])\n\
        p = body - extrude(win.move(0, 0, 3), 30)\n\
        rims = (p.edges(created_by=body, min_z=5) & p.edges(created_by=p)) - p.edges(\"|Z\") - p.edges(radius=11)\n\
        result = rims.fillet(1)\n";
    let e = err(src);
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
