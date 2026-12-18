//! T102 acceptance checks: `shell` opens a planar face that joins its neighbours smoothly.
//!
//! Provenance (analytic, derived in the T102 Research). The cavity is the inward offset of
//! the closed part (convex rounds r > t become r − t, rounds r <= t sharp corners), united
//! with the prism of the open face's inner image run out through the open side.
//! - Rounded box 60 × 40 × 20, R5 corners, open `<Y`, t 2: outer 20·(2400 − (4 − π)·5²);
//!   offset 56 × 36 × 16 with R3 corners: 16·(56·36 − (4 − π)·3²); prism of the image
//!   (x ±25, z 2..18) from y = −18 to −20: 50·2·16.
//! - Rounded box R4, open `<Y`, t 4 (r = t): 20·(2400 − (4 − π)·4²) − 52·36·12 (T099).
//! - Cylinder R10 × 20, R3 top round, open `>Z`, t 1 (Pappus for the rounds):
//!   outer π·10²·17 + π·7²·3 + 2π·(7 + 4·3/(3π))·(π·3²/4);
//!   cavity π·9²·16 + π·7²·2 + 2π·(7 + 4·2/(3π))·(π·2²/4) + π·7²·1 (prism z 19..20).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const PI: f64 = std::f64::consts::PI;

fn volume_of(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid solid");
    assert_eq!(
        OcctKernel.metrics(m.result()).unwrap().solids,
        1,
        "one solid"
    );
    OcctKernel.volume(m.result()).unwrap()
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

fn assert_close(v: f64, expected: f64) {
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
}

#[test]
fn rounded_box_opened_at_a_side_with_rounds_larger_than_the_wall() {
    let v = volume_of(
        "b = extrude(rect(60, 40, center=true).fillet2d(5), 20)\n\
         result = b.shell(b.faces(\"<Y\"), 2)\n",
    );
    let outer = 20.0 * (2400.0 - (4.0 - PI) * 25.0);
    let cavity = 16.0 * (56.0 * 36.0 - (4.0 - PI) * 9.0) + 50.0 * 2.0 * 16.0;
    assert_close(v, outer - cavity); // 13838.40698467796
}

#[test]
fn rounded_box_opened_at_a_side_with_rounds_equal_to_the_wall() {
    let v = volume_of(
        "b = extrude(rect(60, 40, center=true).fillet2d(4), 20)\n\
         result = b.shell(b.faces(\"<Y\"), 4)\n",
    );
    let expected = 20.0 * (2400.0 - (4.0 - PI) * 16.0) - 52.0 * 36.0 * 12.0;
    assert_close(v, expected); // 25261.30964914873
}

#[test]
fn cylinder_with_a_rounded_top_opened_at_the_top() {
    let v = volume_of(
        "c = cylinder(10, 20)\n\
         d = c.fillet(c.edges(\">Z\"), 3)\n\
         result = d.shell(d.faces(\">Z\"), 1)\n",
    );
    let outer =
        PI * 100.0 * 17.0 + PI * 49.0 * 3.0 + 2.0 * PI * (7.0 + 4.0 / PI) * (PI * 9.0 / 4.0);
    let cavity =
        PI * 81.0 * 16.0 + PI * 49.0 * 2.0 + 2.0 * PI * (7.0 + 8.0 / (3.0 * PI)) * PI + PI * 49.0;
    assert_close(v, outer - cavity); // 1481.715016014813
}

/// A round open face (the torus of the top round) joins the side and the top smoothly; the
/// shell still cannot open it.
#[test]
fn a_shell_that_still_fails_names_the_smooth_edge() {
    let e = err("c = cylinder(10, 20)\n\
                 d = c.fillet(c.edges(\">Z\"), 3)\n\
                 result = d.shell(d.faces(type=\"torus\"), 1)\n");
    let text = e.to_string();
    assert!(text.contains("smooth"), "names the smooth join: {text}");
    assert!(!text.contains("too large"), "no false cause: {text}");
    assert!(
        !text.contains("at any thickness"),
        "no claim that planar smooth faces never open: {text}"
    );
}

/// Review finding: a kept face on the plane of the open face (the top of a second tower)
/// must stay closed. Towers R6 × 25 with R2 top rounds: each top is a disc R4 at z 25, its
/// inner image a disc R4 at z 24. Opening one top instead of both keeps the second top and
/// the prism of its image, π·4²·1, as material.
#[test]
fn a_kept_face_on_the_plane_of_the_open_face_stays_closed() {
    let part = "base = box(60, 20, 5, center=true).move(0, 0, 2.5)\n\
                a = cylinder(6, 25).move(-15, 0, 0)\n\
                b = cylinder(6, 25).move(15, 0, 0)\n\
                p = base + a + b\n\
                q = p.fillet(p.edges(\">Z\"), 2)\n";
    let one = eval(
        &OcctKernel,
        &format!("{part}result = q.shell(q.faces(\">Z\", max_x=0), 1)\n"),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(one.result()).unwrap(), "valid solid");
    let kept_top = OcctKernel
        .faces(one.result())
        .unwrap()
        .into_iter()
        .any(|f| {
            f.normal.is_some_and(|n| n[2] > 0.999)
                && (f.center[0] - 15.0).abs() < 1e-6
                && f.center[1].abs() < 1e-6
                && (f.center[2] - 25.0).abs() < 1e-6
                && (f.size - PI * 16.0).abs() < 1e-6 * PI * 16.0
        });
    assert!(kept_top, "the top of tower b (x 15) stays closed");
    let v_one = OcctKernel.volume(one.result()).unwrap();
    let v_both = volume_of(&format!("{part}result = q.shell(q.faces(\">Z\"), 1)\n"));
    assert_close(v_one - v_both, PI * 16.0);
}
