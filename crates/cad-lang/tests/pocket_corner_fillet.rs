//! T078 acceptance checks: a fillet of a pocket corner where a straight pocket wall meets a
//! boss wall.
//!
//! The fault depends on how the boss wall face is parametrized, so each check turns the
//! boss through several angles. The volume never depends on the angle.
//!
//! Provenance of expected values:
//! - Unfilleted: block 60 × 40 × 12 plus the boss r 10 above it (π · 10² · 8), minus the
//!   pocket (rect 30 × 16 at x 5..35 minus the disc r 10) 9 deep: 27539.839819 (pocket
//!   area by numeric integration; cadai and build123d give the same).
//! - Each corner adds 9 · 2.289604 mm²: the region between the line y = 8, the circle r 10
//!   and the R1.5 ball tangent to both (centre (√90, 6.5)) = triangle of the corner and the
//!   two tangent points minus the circular segments of the ball and of the boss circle.
//!   Both corners: 27581.052685; one corner: 27560.446252.
//! - build123d oracle `tests/oracle/pocket_corner_fillet.py` (`oracle/measure.py`):
//!   27581.0526854828 (both), 27560.446252278038 (`CORNERS=1`).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

fn model(angle: u32, edges: &str) -> String {
    format!(
        "base = box(60, 40, 12, center=true).move(15, 0, 6) + cylinder(10, 20).rotate({angle})\n\
         pk = rect(30, 16, center=true).move(20, 0) - circle(10)\n\
         p = base.pocket(pk.move(0, 0, 12), 9)\n\
         f = p.fillet(p.edges(\"|Z\", min_z=7.4, max_z=7.6, {edges}), 1.5)\n"
    )
}

fn assert_volume(src: &str, want: f64) {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{src}\nfailed: {e}"));
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(metrics.valid, "invalid result for {src}");
    assert_eq!(metrics.solids, 1, "solid count for {src}");
    assert!(
        (metrics.volume - want).abs() <= 0.01,
        "volume {} for {src}, expected {want}",
        metrics.volume
    );
}

#[test]
fn both_pocket_corners_at_the_boss_fillet_at_every_boss_angle() {
    for angle in [0, 90, 180, 270] {
        assert_volume(&model(angle, "max_x=7"), 27581.0527);
    }
}

#[test]
fn one_pocket_corner_at_the_boss_fillets_at_every_boss_angle() {
    for angle in [0, 90, 180, 270] {
        assert_volume(&model(angle, "max_x=7, min_y=7"), 27560.4463);
    }
}
