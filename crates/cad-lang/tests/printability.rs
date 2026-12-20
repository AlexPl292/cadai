//! T162 acceptance checks: `printability(part, nozzle=0.4, max_overhang=45, bed=[x, y, z],
//! up=[0, 0, 1])` reports overhangs, bridges, thin walls, small holes and pins, bed fit and
//! the support area; `expect(report, support_area=...)` checks it.
//!
//! Provenance (analytic; the print frame is the part with `up` as +z, the bed at its lowest z):
//! - A surface point with outward normal n overhangs by α = asin(−n·z) from vertical. It
//!   needs support when α > max_overhang. Support area = shadow on the bed = ∫ (−n·z) dA over
//!   that region; overhang area = its surface area.
//! - Box: only the bottom faces down and it lies on the bed → support 0.
//! - T-shape: stem 10 × 10 × 20, bar 30 × 10 × 5 on top (x −10..20). The two arm undersides
//!   are 10 × 10 at z = 20, facing down (α = 90°), wall on one side only → 2 overhangs, area
//!   and support 2 · 100 = 200. Upside down (up = −z) the bar lies on the bed → support 0.
//! - 45° roof: section (0,0) (10,0) (10,10) (20,20) (20,25) (0,25) on XZ, 10 deep. The face
//!   from (10,10) to (20,20) has n = (1, 0, −1)/√2 → α = 45°: passes at max_overhang 45. At
//!   max_overhang 44 it needs support: area 10√2 · 10 = 141.421, shadow 10 · 10 = 100.
//! - 60° roof: the face goes from (10,10) to (10 + 5·tan 60°, 15) = (18.660254, 15), length
//!   √(8.660254² + 5²) = 10 → area 100, n = (5, 0, −8.660254)/10 → α = 60°, shadow
//!   8.660254 · 10 = 86.60254. At max_overhang 60 it passes.
//! - Sphere R = 10: the region α > 45° is the cap within 45° of the bottom point. Shadow
//!   π(R sin 45°)² = πR²/2 = 157.0796; cap area 2πR²(1 − cos 45°) = 184.0302; worst 90°.
//! - Fin 0.5 thick (< 2 · 0.4) on a base → one thin wall 0.5. A 1.0 fin is not thin (≥ 0.8).
//! - Hole and pin d = 0.3 (< nozzle 0.4) → one small hole / one small pin, d 0.3.
//! - Box 221 × 100 × 10 on bed 220 × 220 × 250 → does not fit (x by 1); 220 × 100 × 10 fits.
//! - Bridge: block 30 × 10 × 10 with a tunnel 10 wide, 5 high through y (x 10..20). Its roof
//!   (z = 5, 10 × 10) has walls going down on both sides → bridge 100, support 0.

use std::rc::Rc;

use cad_kernel::OcctKernel;
use cad_lang::{eval, LangError, Model, Printability, Session};

const T_SHAPE: &str = "stem = box(10, 10, 20)\n\
     bar = box(30, 10, 5).move(-10, 0, 20)\n\
     t = stem + bar\n";

const ROOF45: &str =
    "s = polygon([[0, 0], [10, 0], [10, 10], [20, 20], [20, 25], [0, 25]], plane=XZ)\n\
     roof = extrude(s, 10)\n";

const ROOF60: &str = "w = 10 + 5 * tan(60)\n\
     s = polygon([[0, 0], [10, 0], [10, 10], [w, 15], [w, 25], [0, 25]], plane=XZ)\n\
     roof = extrude(s, 10)\n";

const BRIDGE: &str = "block = box(30, 10, 10)\n\
     tunnel = box(10, 12, 6).move(10, -1, -1)\n\
     arch = block - tunnel\n";

fn ok(src: &str) -> Model<cad_kernel::OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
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

/// The single printability report of the program `src`.
fn report(src: &str) -> Rc<Printability> {
    let m = ok(src);
    assert_eq!(m.printability.len(), 1, "one report expected");
    Rc::clone(&m.printability[0])
}

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1.0)
}

#[test]
fn box_needs_no_support() {
    let r = report("b = box(20, 10, 5)\np = printability(b)\n");
    assert!(r.overhangs.is_empty(), "{:?}", r.overhangs);
    assert_eq!(r.support_area, 0.0);
    assert_eq!(r.overhang_area, 0.0);
    assert!(r.thin_walls.is_empty());
    assert!(r.small_features.is_empty());
    assert!(r.bed.is_none());
}

#[test]
fn t_shape_arms_need_support() {
    let r = report(&format!("{T_SHAPE}p = printability(t)\n"));
    assert_eq!(r.overhangs.len(), 2, "{:?}", r.overhangs);
    for o in &r.overhangs {
        assert!(!o.bridge);
        assert!(close(o.area, 100.0, 1e-9), "{o:?}");
        assert!(close(o.support, 100.0, 1e-9), "{o:?}");
        assert!(close(o.worst_angle, 90.0, 1e-9), "{o:?}");
        assert!(close(o.bbox.min[2], 20.0, 1e-9) && close(o.bbox.max[2], 20.0, 1e-9));
    }
    assert!(close(r.support_area, 200.0, 1e-9), "{}", r.support_area);
    assert!(close(r.overhang_area, 200.0, 1e-9), "{}", r.overhang_area);
    assert_eq!(r.bridge_area, 0.0);
}

#[test]
fn t_shape_upside_down_needs_no_support() {
    let r = report(&format!("{T_SHAPE}p = printability(t, up=[0, 0, -1])\n"));
    assert_eq!(r.support_area, 0.0, "{:?}", r.overhangs);
}

#[test]
fn roof_at_45_degrees_passes_the_45_degree_limit() {
    let r = report(&format!("{ROOF45}p = printability(roof)\n"));
    assert_eq!(r.support_area, 0.0, "{:?}", r.overhangs);
    let r = report(&format!(
        "{ROOF45}p = printability(roof, max_overhang=44)\n"
    ));
    assert_eq!(r.overhangs.len(), 1, "{:?}", r.overhangs);
    assert!(
        close(r.overhang_area, 100.0 * 2f64.sqrt(), 1e-9),
        "{}",
        r.overhang_area
    );
    assert!(close(r.support_area, 100.0, 1e-9), "{}", r.support_area);
    assert!(close(r.overhangs[0].worst_angle, 45.0, 1e-6));
}

#[test]
fn roof_at_60_degrees_needs_support_below_a_60_degree_limit() {
    let r = report(&format!("{ROOF60}p = printability(roof)\n"));
    assert_eq!(r.overhangs.len(), 1, "{:?}", r.overhangs);
    let o = &r.overhangs[0];
    assert!(close(o.worst_angle, 60.0, 1e-6), "{o:?}");
    assert!(close(r.overhang_area, 100.0, 1e-9), "{}", r.overhang_area);
    assert!(
        close(r.support_area, 86.60254037844386, 1e-9),
        "{}",
        r.support_area
    );
    let r = report(&format!(
        "{ROOF60}p = printability(roof, max_overhang=60)\n"
    ));
    assert_eq!(r.support_area, 0.0, "{:?}", r.overhangs);
}

#[test]
fn sphere_support_follows_the_cap_formula() {
    let r = report("s = sphere(10)\np = printability(s)\n");
    let shadow = std::f64::consts::PI * 100.0 / 2.0;
    let cap = 2.0 * std::f64::consts::PI * 100.0 * (1.0 - 0.5f64.sqrt());
    assert!(
        close(r.support_area, shadow, 0.005),
        "{} vs {shadow}",
        r.support_area
    );
    assert!(
        close(r.overhang_area, cap, 0.005),
        "{} vs {cap}",
        r.overhang_area
    );
    let worst = r
        .overhangs
        .iter()
        .map(|o| o.worst_angle)
        .fold(0.0, f64::max);
    assert!(close(worst, 90.0, 0.005), "{worst}");
}

#[test]
fn half_millimetre_fin_is_a_thin_wall() {
    let r = report(
        "base = box(20, 20, 5)\nfin = box(0.5, 20, 15).move(10, 0, 5)\nf = base + fin\n\
         p = printability(f)\n",
    );
    assert_eq!(r.thin_walls.len(), 1, "{:?}", r.thin_walls);
    assert!(close(r.thin_walls[0].thickness, 0.5, 1e-9));
    let r = report(
        "base = box(20, 20, 5)\nfin = box(1, 20, 15).move(10, 0, 5)\nf = base + fin\n\
         p = printability(f)\n",
    );
    assert!(r.thin_walls.is_empty(), "{:?}", r.thin_walls);
    let r = report(
        "base = box(20, 20, 5)\nfin = box(0.5, 20, 15).move(10, 0, 5)\nf = base + fin\n\
         p = printability(f, nozzle=0.2)\n",
    );
    assert!(r.thin_walls.is_empty(), "{:?}", r.thin_walls);
}

#[test]
fn small_hole_and_small_pin_are_found() {
    let r = report(
        "b = box(10, 10, 5)\nh = b - cylinder(0.15, 7).move(5, 5, -1)\np = printability(h)\n",
    );
    assert_eq!(r.small_features.len(), 1, "{:?}", r.small_features);
    assert!(r.small_features[0].hole);
    assert!(close(r.small_features[0].diameter, 0.3, 1e-9));
    let r = report(
        "b = box(10, 10, 5)\nq = b + cylinder(0.15, 3).move(5, 5, 5)\np = printability(q)\n",
    );
    assert_eq!(r.small_features.len(), 1, "{:?}", r.small_features);
    assert!(!r.small_features[0].hole);
    assert!(close(r.small_features[0].diameter, 0.3, 1e-9));
    let r = report(
        "b = box(10, 10, 5)\nh = b - cylinder(0.25, 7).move(5, 5, -1)\np = printability(h)\n",
    );
    assert!(r.small_features.is_empty(), "{:?}", r.small_features);
}

#[test]
fn part_one_millimetre_larger_than_the_bed_does_not_fit() {
    let r = report("b = box(221, 100, 10)\np = printability(b, bed=[220, 220, 250])\n");
    let bed = r.bed.expect("bed given");
    assert!(!bed.fits());
    assert!(close(bed.size[0], 221.0, 1e-9) && close(bed.size[1], 100.0, 1e-9));
    assert!(r.text.contains("exceeds"), "{}", r.text);
    let r = report("b = box(220, 100, 10)\np = printability(b, bed=[220, 220, 250])\n");
    assert!(r.bed.expect("bed given").fits());
}

#[test]
fn tunnel_roof_is_a_bridge() {
    let r = report(&format!("{BRIDGE}p = printability(arch)\n"));
    assert_eq!(r.overhangs.len(), 1, "{:?}", r.overhangs);
    assert!(r.overhangs[0].bridge);
    assert!(close(r.bridge_area, 100.0, 1e-9), "{}", r.bridge_area);
    assert_eq!(r.support_area, 0.0);
    assert_eq!(r.overhang_area, 0.0);
}

#[test]
fn observation_prints_the_report() {
    let mut s = Session::new(&OcctKernel);
    let text = s
        .eval(&format!(
            "{T_SHAPE}p = printability(t, bed=[220, 220, 250])\nresult = t\n"
        ))
        .unwrap();
    assert!(text.contains("printability"), "{text}");
    assert!(text.contains("overhang"), "{text}");
    assert!(text.contains("z=20"), "{text}");
    assert!(text.contains("support 200"), "{text}");
    assert!(text.contains("fits"), "{text}");
}

#[test]
fn expect_checks_the_support_area() {
    let m = ok(&format!(
        "{T_SHAPE}expect(printability(t), support_area=200)\n\
         expect(printability(t), support_area=0)\n\
         b = box(221, 100, 10)\n\
         expect(printability(b, bed=[220, 220, 250]), fits_bed=false, thin_walls=0)\n\
         result = t\n"
    ));
    assert_eq!(m.checks.len(), 4, "{:?}", m.checks);
    assert_eq!(m.checks[0].quantity, "support_area");
    assert!(m.checks[0].passed());
    assert!(!m.checks[1].passed());
    assert!(close(m.checks[1].measured, 200.0, 1e-9));
    assert!(m
        .checks
        .iter()
        .any(|c| c.quantity == "fits_bed" && c.passed()));
    assert!(m
        .checks
        .iter()
        .any(|c| c.quantity == "thin_walls" && c.passed()));
}

#[test]
fn bad_arguments_are_clear_errors() {
    // A named argument's error is at its name: `nozzle` starts at col 21 of `p = printability(b, nozzle=0)`.
    let e = err("b = box(1, 1, 1)\np = printability(b, nozzle=0)\n");
    assert_eq!((e.line, e.col), (2, 21), "{e}");
    assert!(e.message.contains("nozzle"), "{e}");
    let e = err("b = box(1, 1, 1)\np = printability(b, max_overhang=90)\n");
    assert!(e.message.contains("max_overhang"), "{e}");
    let e = err("b = box(1, 1, 1)\np = printability(b, max_overhang=0)\n");
    assert!(e.message.contains("max_overhang"), "{e}");
    let e = err("b = box(1, 1, 1)\np = printability(b, bed=[220, 0, 250])\n");
    assert!(e.message.contains("bed"), "{e}");
    let e = err("b = box(1, 1, 1)\np = printability(b, up=[0, 0, 0])\n");
    assert!(e.message.contains("up"), "{e}");
    let e = err("p = printability(XY)\n");
    assert!(e.message.contains("shape"), "{e}");
    let e = err("b = box(1, 1, 1)\nexpect(printability(b), suport_area=0)\n");
    assert!(e.hint.contains("support_area"), "{e}");
    let e = err("b = box(1, 1, 1)\nexpect(printability(b), fits_bed=true)\n");
    assert!(e.message.contains("bed"), "{e}");
    let e = err("b = box(1, 1, 1)\np = printability(b)\nq = p + b\n");
    assert_eq!(e.line, 3, "{e}");
}
