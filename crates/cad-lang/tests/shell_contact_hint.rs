//! T090 acceptance checks: the hint for a shell at a tangent contact fits that contact.
//!
//! Provenance (`cad eval` on the base commit 7e94481):
//! - A boss r10 at x = 50 from z = 0 on a box 60 wide touches the box side x = 60 along
//!   z 0..20; the shared normal is +X. A move of the boss along -X works only beyond the
//!   wall t = 2 (−1.999 fails, −2.001 works); a move of 0.001 in any direction fails.
//! - Volume after the move (analytic): the boss lies ≥ t inside the plate wall. Solid
//!   48000 + 1000π; cavity 56·36·18 + 64π·10 + 2π(10(4 − π) − 4/3) (plate, boss bore r8 from
//!   z 18 to 28, and the ring at the concave junction circle r10 z20, by Pappus: square 2×2
//!   minus a quarter circle r2, centroid 4/3/(4 − π) from the corner). Shell volume
//!   11712 + (280 + 8/3)π + 20π² = 12797.415611436501.
//! - The T074 tube (top line on the top face z = 30, normal +Z, wall 3): axis z 14.001 fails,
//!   13.999 works.
//! - The T089 hub (R18 corners touch an R42 plate rim from inside): no 0.001 radius change
//!   makes the shell work (R17.999, R15.999, plate R42.001, R43, R44.001 all fail).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

fn boss(at: &str) -> String {
    format!(
        "plate = box(60, 40, 20)\n\
         boss = cylinder(10, 30).move(50, 20, 0){at}\n\
         j = plate + boss\n\
         s = j.shell(j.faces(\"<Z\"), 2)\n"
    )
}

const BODY: &str = "c = 30\n\
     yc = sqrt(60 * 60 - c * c)\n\
     tx = c * 40 / 60\n\
     ty = yc * 20 / 60\n\
     outline = polyline([[tx, ty], arc([c + 20, 0], [tx, -ty]), arc([0, -(yc - 40)], [-tx, -ty]), arc([-c - 20, 0], [-tx, ty]), arc([0, yc - 40], [tx, ty])])\n\
     body = extrude(outline, 30)\n";

fn tube(z: &str) -> String {
    format!(
        "{BODY}tube = cylinder(13, 40).rotate(-90, X).move(0, -20, {z})\n\
         joined = body + tube\n\
         r = joined.shell(joined.faces(\"<Z\"), 3)\n"
    )
}

const HUB: &str = "c1 = [0, 24]\n\
     c2 = [24 * cos(210), 24 * sin(210)]\n\
     c3 = [24 * cos(330), 24 * sin(330)]\n\
     tri = hull([circle(18, at=c1), circle(18, at=c2), circle(18, at=c3)])\n\
     hub = extrude(tri, 20)\n\
     plate = hub + cylinder(42, 3).move(0, 0, 20)\n\
     s = plate.shell(plate.faces(\"<Z\"), 2)\n";

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

#[test]
fn a_boss_at_a_side_wall_gets_a_move_along_x_beyond_the_wall() {
    let e = err(&boss(""));
    assert!(
        e.message.contains("tangent contact at (60, 20, 20)"),
        "names the contact: {e}"
    );
    assert!(e.hint.contains(".move(-2.001, 0, 0)"), "move along -X: {e}");
    assert!(!e.hint.contains(".move(0, 0, -0.001)"), "no Z move: {e}");
}

#[test]
fn the_boss_moved_as_the_hint_says_shells_like_the_formula() {
    let m = eval(&OcctKernel, &boss(".move(-2.001, 0, 0)")).unwrap_or_else(|e| panic!("{e}"));
    let v = OcctKernel.volume(m.result()).unwrap();
    let pi = std::f64::consts::PI;
    let expected = 11712.0 + (280.0 + 8.0 / 3.0) * pi + 20.0 * pi * pi;
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
    assert!(OcctKernel.is_valid(m.result()).unwrap());
}

#[test]
fn a_tube_on_the_top_face_gets_a_move_down_beyond_the_wall() {
    let e = err(&tube("17"));
    assert!(e.hint.contains(".move(0, 0, -3.001)"), "move along -Z: {e}");
}

#[test]
fn the_tube_moved_as_the_hint_says_shells() {
    let m = eval(&OcctKernel, &tube("13.999")).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
}

#[test]
fn round_in_round_contacts_get_no_tiny_change() {
    let e = err(HUB);
    assert!(
        e.message.contains("tangent contact at (0, 42, 20)"),
        "names a contact: {e}"
    );
    assert!(!e.hint.contains(".move("), "no move: {e}");
    assert!(!e.hint.contains('→'), "no radius change: {e}");
    assert!(e.hint.contains("offset2d"), "keeps the cavity cut: {e}");
}
