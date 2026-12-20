//! T162 review checks for `printability`.
//!
//! Provenance (analytic):
//! - Shelf 20 × 20 × 2 at z = 20 on two posts 2 × 5 at x 0..2 (y 0..5 and y 15..20): the
//!   underside is 400 − 2 · 10 = 380 mm², facing down, held on the x = 0 side only → it
//!   overhangs, support 380 (not a bridge).
//! - Cone r = 10, apex at h, printed upside down (up = −z): the side is a cone whose surface
//!   makes the half angle β (tan β = r/h) with vertical. h = 10 → β = 45°: passes the 45°
//!   limit, support 0. h = 10/tan 60° → β = 60°: support = its shadow, the base disc πr² =
//!   314.159; area = πr·√(r² + h²) = 362.760.
//! - Tube r 10 outside, 9.7 inside: wall 0.3 (< 0.8) → one thin wall 0.3. Inside 9.1: wall 0.9
//!   → none.
//! - Fillets R0.1 on the vertical box edges are quarter cylinders, not holes or pins.

use std::f64::consts::PI;
use std::rc::Rc;

use cad_kernel::OcctKernel;
use cad_lang::{eval, Printability};

fn report(src: &str) -> Rc<Printability> {
    match eval(&OcctKernel, src) {
        Ok(m) => Rc::clone(&m.printability[0]),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1.0)
}

#[test]
fn shelf_on_two_posts_on_one_side_is_not_a_bridge() {
    let r = report(
        "shelf = box(20, 20, 2).move(0, 0, 20)\n\
         s = shelf + box(2, 5, 20) + box(2, 5, 20).move(0, 15, 0)\n\
         p = printability(s)\n",
    );
    assert!(r.overhangs.iter().all(|o| !o.bridge), "{:?}", r.overhangs);
    assert!(close(r.support_area, 380.0, 1e-9), "{}", r.support_area);
}

#[test]
fn cone_at_the_limit_passes_and_steeper_cone_follows_the_formula() {
    let r = report("c = cone(10, 0, 10)\np = printability(c, up=[0, 0, -1])\n");
    assert_eq!(r.support_area, 0.0, "{:?}", r.overhangs);
    let h = 10.0 / 3f64.sqrt();
    let r = report(&format!(
        "c = cone(10, 0, {h})\np = printability(c, up=[0, 0, -1])\n"
    ));
    assert!(
        close(r.support_area, PI * 100.0, 0.005),
        "{}",
        r.support_area
    );
    let area = PI * 10.0 * (100.0 + h * h).sqrt();
    assert!(close(r.overhang_area, area, 0.005), "{}", r.overhang_area);
}

#[test]
fn thin_tube_wall_is_a_thin_wall() {
    let r =
        report("t = cylinder(10, 20) - cylinder(9.7, 22).move(0, 0, -1)\np = printability(t)\n");
    assert_eq!(r.thin_walls.len(), 1, "{:?}", r.thin_walls);
    assert!(close(r.thin_walls[0].thickness, 0.3, 1e-9));
    let r =
        report("t = cylinder(10, 20) - cylinder(9.1, 22).move(0, 0, -1)\np = printability(t)\n");
    assert!(r.thin_walls.is_empty(), "{:?}", r.thin_walls);
}

#[test]
fn small_fillets_are_not_pins() {
    let r = report("b = box(10, 10, 5).edges(\"|Z\").fillet(0.1)\np = printability(b)\n");
    assert!(r.small_features.is_empty(), "{:?}", r.small_features);
}

#[test]
fn fits_bed_takes_true_or_false() {
    let e = match eval(
        &OcctKernel,
        "b = box(10, 10, 10)\nexpect(printability(b, bed=[5, 5, 5]), fits_bed=7)\n",
    ) {
        Ok(_) => panic!("expected an error"),
        Err(e) => e,
    };
    assert!(e.message.contains("fits_bed"), "{e}");
}
