//! T298 acceptance checks: `at=` points of `fillet2d` are in the coordinates of the plane the
//! profile was drawn on. An in-plane `move`, `rotate` or `mirror` of a profile and the operand
//! order of a profile union do not change them; a profile moved out of its plane reads `at=`
//! in its new plane.
//!
//! Provenance of expected values: analytic.
//! - Rectangle 10 × 4, R1 at one 90° corner, extruded by 1: the corner loses (1 − π/4)·r², so
//!   the volume is 40 − (1 − π/4) = 39.785398. The round face is a quarter cylinder r 1,
//!   height 1: its centre of mass lies 2r/π from the arc centre along each in-plane axis
//!   (centroid of a quarter arc), at mid height. Corner (25, 4) → arc centre (24, 3) → centre
//!   of mass (24 + 2/π, 3 + 2/π, 0.5).
//! - Rotation by 180° about Z maps (x, y) → (−x, −y): the rectangle x 10..20, y 0..4 goes to
//!   x −20..−10, y −4..0. Corner (−20, −4) → arc centre (−19, −3).
//! - Mirror about YZ maps x → −x: the rectangle goes to x −20..−10, y 0..4.
//! - Rotation by +90° about X maps (x, y, z) → (x, −z, y) (right-hand rule): the rectangle goes
//!   to the plane y = 0 with normal −Y; its local axes are x = X and y = normal × x = Z, so the
//!   corner (20, 4) of the drawing is at (20, 0, 4) and has plane coordinates (20, 4). The
//!   extrusion by 1 fills y −1..0.
//! - 2020 star: three arms (hull of an R6 circle at x = 35 and the points (0, ±y0)), each with
//!   sides at ±11° to its axis, turned to 180°, 60° and −60°, plus a disk r 11. The concave
//!   corners lie on the rays 0°, 120°, 240° at rc = apex·tan 11° / (sin 60° + tan 11°·cos 60°)
//!   (the side of the arm at 60° crosses the ray 0° there). The outline is the polygon
//!   corner → R6 tangent points → corner (shoelace area) plus three R6 end segments
//!   (r²/2·(α − sin α), α = 180° − 22° = 158°, the arc between the tangent points
//!   (35 + 6 sin 11°, ±6 cos 11°)). An R22 round at a concave corner whose open side spans
//!   β = 120° + 22° = 142° adds R²·(1/tan(β/2) − (π − β)/2). Sum for height 1: 1926.5223.

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn metrics(m: &Model<OcctShape>) -> Metrics {
    let x = OcctKernel.metrics(m.result()).unwrap();
    assert!(x.valid, "invalid result");
    assert_eq!(x.solids, 1);
    x
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

/// Faces of the result that are cylinders of radius `r`.
fn round_faces(m: &Model<OcctShape>, r: f64) -> Vec<[f64; 3]> {
    OcctKernel
        .faces(m.result())
        .unwrap()
        .into_iter()
        .filter(|f| f.radius.is_some_and(|x| (x - r).abs() < 1e-6))
        .map(|f| f.center)
        .collect()
}

fn assert_close(got: f64, want: f64, tol: f64, what: &str) {
    assert!(
        (got - want).abs() <= tol,
        "{what}: got {got}, expected {want} (tol {tol})"
    );
}

const RECT: &str = "polygon([[10, 0], [20, 0], [20, 4], [10, 4]])";
const ONE_ROUND: f64 = 40.0 - (1.0 - PI / 4.0);

/// The profile expression `profile` rounded R1 at `at`, extruded by 1: one round face at
/// `center` and the volume of the rectangle with one corner rounded.
fn check_one_round(profile: &str, at: &str, center: [f64; 3]) {
    let src = format!("p = fillet2d({profile}, 1, at=[{at}])\nresult = extrude(p, 1)\n");
    let m = ok(&src);
    assert_close(metrics(&m).volume, ONE_ROUND, 1e-6, &src);
    let rounds = round_faces(&m, 1.0);
    assert_eq!(rounds.len(), 1, "{src}: round faces {rounds:?}");
    for i in 0..3 {
        assert_close(
            rounds[0][i],
            center[i],
            1e-3,
            &format!("{src}: centre[{i}]"),
        );
    }
}

const Q: f64 = 2.0 / PI;

#[test]
fn moved_profile_reads_at_in_the_drawing_plane() {
    check_one_round(
        &format!("{RECT}.move(5, 0)"),
        "[25, 4]",
        [24.0 + Q, 3.0 + Q, 0.5],
    );
}

#[test]
fn rotated_profile_reads_at_in_the_drawing_plane() {
    check_one_round(
        &format!("{RECT}.rotate(180)"),
        "[-20, -4]",
        [-19.0 - Q, -3.0 - Q, 0.5],
    );
}

#[test]
fn mirrored_profile_reads_at_in_the_drawing_plane() {
    check_one_round(
        &format!("{RECT}.mirror(YZ)"),
        "[-20, 4]",
        [-19.0 - Q, 3.0 + Q, 0.5],
    );
}

#[test]
fn union_operand_order_does_not_change_at() {
    // A square inside the rectangle leaves the outline unchanged. Either operand first, the
    // plane coordinates are those of XY.
    for profile in [
        format!("({RECT}.rotate(180) + rect(2, 2, at=[-15, -2]))"),
        format!("(rect(2, 2, at=[-15, -2]) + {RECT}.rotate(180))"),
    ] {
        check_one_round(&profile, "[-20, -4]", [-19.0 - Q, -3.0 - Q, 0.5]);
    }
}

#[test]
fn profile_moved_out_of_its_plane_reads_at_in_its_new_plane() {
    // move(0, 0, 5): the plane XY.offset(5), same plane coordinates.
    check_one_round(
        &format!("{RECT}.move(0, 0, 5)"),
        "[20, 4]",
        [19.0 + Q, 3.0 + Q, 5.5],
    );
    // A move with an in-plane part and an out-of-plane part: only the in-plane part leaves the
    // coordinates alone.
    check_one_round(
        &format!("{RECT}.move(5, 0, 5)"),
        "[25, 4]",
        [24.0 + Q, 3.0 + Q, 5.5],
    );
    // rotate(90, axis=X): plane y = 0, local x = X, local y = Z.
    check_one_round(
        &format!("{RECT}.rotate(90, axis=X)"),
        "[20, 4]",
        [19.0 + Q, -0.5, 3.0 + Q],
    );
}

#[test]
fn not_at_a_corner_lists_corners_in_the_at_coordinates() {
    let e = err(&format!(
        "p = fillet2d({RECT}.move(5, 0), 1, at=[[20, 2]])\nresult = extrude(p, 1)\n"
    ));
    assert!(e.message.contains("not at a corner"), "{e}");
    assert!(
        e.hint.contains("[15, 0], [25, 0], [25, 4], [15, 4]"),
        "corners not in the drawing plane: {e}"
    );
}

#[test]
fn two_points_at_one_corner_are_an_error() {
    let src =
        format!("p = fillet2d({RECT}, 1, at=[[10.2, 0.1], [9.6, 0.3]])\nresult = extrude(p, 1)\n");
    let e = err(&src);
    assert_eq!((e.line, e.col), (1, 81), "{e}");
    for s in ["[10.2, 0.1]", "[9.6, 0.3]", "[10, 0]"] {
        assert!(e.to_string().contains(s), "missing {s}: {e}");
    }
}

const STAR: &str = "bc = 35\n\
    re = 6\n\
    t = tan(11)\n\
    apex = bc + re / sin(11)\n\
    y0 = apex * t\n\
    arm = hull([circle(re, at=[bc, 0]), polygon([[0, y0], [0, -y0], [-1, 0]])])\n\
    star0 = arm.rotate(180) + arm.rotate(60) + arm.rotate(-60) + circle(11)\n\
    rc = apex * t / (sin(60) + t * cos(60))\n\
    star = fillet2d(star0, 22, at=[[rc, 0], [rc * cos(120), rc * sin(120)], [rc * cos(240), rc * sin(240)]])\n\
    result = extrude(star, 1)\n";

/// Analytic area of the star with its three concave corners rounded R22 (header).
fn star_area() -> f64 {
    let d = f64::to_radians;
    let t = d(11.0).tan();
    let apex = 35.0 + 6.0 / d(11.0).sin();
    let rc = apex * t / (d(60.0).sin() + t * d(60.0).cos());
    let rot = |p: [f64; 2], a: f64| {
        let (s, c) = d(a).sin_cos();
        [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
    };
    let lo = [35.0 + 6.0 * d(11.0).sin(), -6.0 * d(11.0).cos()];
    let up = [lo[0], -lo[1]];
    let mut pts = Vec::new();
    for axis in [60.0, 180.0, 300.0] {
        pts.push(rot([rc, 0.0], axis - 60.0));
        pts.push(rot(lo, axis));
        pts.push(rot(up, axis));
    }
    let n = pts.len();
    let shoelace: f64 = (0..n)
        .map(|i| {
            let (p, q) = (pts[i], pts[(i + 1) % n]);
            p[0] * q[1] - q[0] * p[1]
        })
        .sum::<f64>()
        .abs()
        / 2.0;
    let alpha = d(158.0);
    let segment = 36.0 / 2.0 * (alpha - alpha.sin());
    let beta = d(142.0);
    let gain = 22.0 * 22.0 * (1.0 / (beta / 2.0).tan() - (PI - beta) / 2.0);
    shoelace + 3.0 * segment + 3.0 * gain
}

#[test]
fn star_rounds_all_three_concave_corners() {
    let want = star_area();
    assert_close(want, 1926.5223, 1e-4, "analytic star area");
    let m = ok(STAR);
    assert_close(metrics(&m).volume, want, 1e-6 * want, "star volume");
    assert_eq!(round_faces(&m, 22.0).len(), 3, "R22 faces");
}
