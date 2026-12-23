//! T239 acceptance checks: a cut after `full_round` of a sloped rib that runs into a boss
//! removes exactly the tool's volume inside the part.
//!
//! Provenance of expected values (analytic):
//! - The bore `cylinder(7.5, 40).move(60, 15, -5)` crosses the whole part only inside the
//!   boss `cylinder(10, 25).move(60, 15, 0)` and the plate below it (z 0..25), so it removes
//!   π·7.5²·25 = 4417.864669.
//! - The lug hole `cylinder(5, 40).rotate(-90, axis=X).move(20, -5, -5)` crosses the lug
//!   `cylinder(10, 30).rotate(-90, axis=X).move(20, 0, -5)` along its axis (y 0..30) and
//!   lies wholly inside it (r 5 < r 10), so it removes π·5²·30. With the bore,
//!   π·7.5²·25 + π·5²·30 = 6774.059159.
//! - The rounded part's own volume is not an expected value: each check takes it from the
//!   same program cut off before the holes, and asserts only the removed volume.

use std::f64::consts::PI;

use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

/// Volume of a valid one-solid result.
fn volume(src: &str) -> f64 {
    let m = ok(src);
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck:\n{src}");
    assert_eq!(metrics.solids, 1, "{src}");
    metrics.volume
}

fn assert_removed(base: &str, cut: &str, want: f64) {
    let before = volume(&format!("{base}result = rounded\n"));
    let after = volume(&format!("{base}result = {cut}\n"));
    let removed = before - after;
    assert!(
        (removed - want).abs() <= 1e-6 * want,
        "`{cut}` removed {removed}, expected {want} (rounded {before}, result {after})"
    );
}

/// R of T239: plate, boss, sloped rib into the boss, `full_round` on the rib top.
const R: &str = "plate = box(80, 30, 5)\n\
                 boss = plate + cylinder(10, 25).move(60, 15, 0)\n\
                 web = rib(boss, [[5, 5], [52, 5 + 47 / 3]], 4, plane=XZ.offset(-15), \
                 direction=[0, -1])\n\
                 rounded = web.faces(created_by=web, type=\"plane\", min_z=12).full_round()\n\
                 bore = cylinder(7.5, 40).move(60, 15, -5)\n";

/// R2 of T239: R with the lug of ModelMania 2024 P1 before the rib.
const R2: &str = "plate = box(80, 30, 5)\n\
                  boss = plate + cylinder(10, 25).move(60, 15, 0)\n\
                  lug = boss + cylinder(10, 30).rotate(-90, axis=X).move(20, 0, -5)\n\
                  web = rib(lug, [[5, 5], [52, 5 + 47 / 3]], 4, plane=XZ.offset(-15), \
                  direction=[0, -1])\n\
                  rounded = web.faces(created_by=web, type=\"plane\", min_z=12).full_round()\n\
                  bore = cylinder(7.5, 40).move(60, 15, -5)\n\
                  hole = cylinder(5, 40).rotate(-90, axis=X).move(20, -5, -5)\n";

#[test]
fn bore_through_the_boss_after_the_round_removes_the_bore() {
    assert_removed(R, "rounded - bore", PI * 7.5 * 7.5 * 25.0);
}

#[test]
fn bore_and_lug_hole_after_the_round_remove_both_in_either_order() {
    let want = PI * 7.5 * 7.5 * 25.0 + PI * 5.0 * 5.0 * 30.0;
    assert_removed(R2, "rounded - bore - hole", want);
    assert_removed(R2, "rounded - hole - bore", want);
}
