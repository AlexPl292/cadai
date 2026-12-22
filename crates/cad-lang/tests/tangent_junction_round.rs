//! T196 acceptance checks: a fillet whose edges end where a side runs tangentially into a
//! boss wall gives a solid; the round ends against the boss wall.
//!
//! Provenance: `tests/oracle/tangent_junction_rounds.py` (analytic formulas, quadrature in
//! two orders that agree to 1e-9). The round of each picked line removes its corner section
//! S (area 4 - π for R2) from its square end up to the boss wall; two rounds that meet at a
//! square corner meet in a mitre (overlap 16 - 8/3 - 4π counted once); the R30 arc round is
//! by Pappus. The same model gives the build123d oracle volume of the 0.1 inset plate
//! (`tests/oracle/tangent_junction_nudged.py`, OCCT's own fillet) to 7e-12.
//! In reproducer A, `type="line"` picks the two side lines and the 25 long end line at x = 0.
//! T198 slanted plate: at depth w below the top the removed region is the plate outside the
//! boss disc minus the plate shrunk by the round's depth on the picked sides (`slanted()`).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

/// Reproducer A with the plate `inset` narrower on each side.
fn plate(inset: &str, edges: &str) -> String {
    format!(
        "plate = extrude(rect(100, 25 - 2 * {inset}, plane=plane([0, -12.5 + {inset}, 0], Z)), 6)\n\
         boss = cylinder(12.5, 20).move(100, 0, 0)\n\
         body = plate + boss\n\
         f = body.fillet({edges}, 2)\n"
    )
}

const LINES: &str = "body.edges(created_by=plate, min_z=5.9, max_z=6.1, type=\"line\")";

/// Volume of the valid result of `src` (largest tolerance <= 1e-3).
fn solid_volume(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected a solid: {e}\n{src}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid: {src}");
    let tol = OcctKernel.max_tolerance(m.result()).unwrap();
    assert!(tol <= 1e-3, "largest tolerance {tol}: {src}");
    OcctKernel.volume(m.result()).unwrap()
}

fn assert_close(v: f64, expected: f64) {
    assert!(
        (v - expected).abs() <= 1e-6 * expected,
        "volume {v} vs {expected} (diff {})",
        v - expected
    );
}

#[test]
fn a_plate_tangent_to_the_boss_rounds_up_to_the_wall() {
    // tangent_junction_rounds.py nudged(0.0)
    assert_close(solid_volume(&plate("0", LINES)), 23158.35928436834);
}

#[test]
fn a_plate_nearly_tangent_to_the_boss_rounds_up_to_the_wall() {
    // tangent_junction_rounds.py nudged(0.001): side at 0.7° to the boss wall.
    assert_close(solid_volume(&plate("0.001", LINES)), 23157.17275711974);
}

#[test]
fn a_hull_arm_rounds_up_to_its_boss() {
    let src = "plate = extrude(hull([circle(30), circle(12.5, at=[125, 0])]), 6)\n\
               boss = cylinder(12.5, 20).move(125, 0, 0)\n\
               body = plate + boss\n\
               f = body.fillet(body.edges(min_z=5.9, max_z=6.1) - body.edges(created_by=boss), 2)\n";
    // tangent_junction_rounds.py hull()
    assert_close(solid_volume(src), 48720.84218234582);
}

/// Review check: a fallback result with the wrong volume is discarded. A void (R0.15 rod,
/// x 20..60) inside the material the round removes makes the cut remove less than the
/// round's pieces: the fillet's own error stays, no solid.
#[test]
fn a_round_over_a_void_keeps_the_fillet_error() {
    let src = plate("0", LINES).replace(
        "body = plate + boss\n",
        "body = plate + boss - cylinder(0.15, 40).rotate(90, Y).move(20, 12.2, 5.7)\n",
    );
    assert!(src.contains("cylinder(0.15"), "{src}");
    if let Ok(m) = eval(&OcctKernel, &src) {
        panic!(
            "expected the fillet error, got a solid of volume {}",
            OcctKernel.volume(m.result()).unwrap()
        );
    }
}

/// Review check: the error of a refused case (a spline end) names the ends that work.
#[test]
fn the_refused_case_names_the_ends_that_work() {
    let src = "plate = extrude(polyline([[0, -12.5], [100, -12.5], [100, 12.5], [10, 12.5], spline([[3, 0], [0, -12.5]])]), 6)\n\
               boss = cylinder(12.5, 20).move(100, 0, 0)\n\
               body = plate + boss\n\
               f = body.fillet(body.edges(created_by=plate, min_z=5.9, max_z=6.1) - body.edges(type=\"circle\"), 2)\n";
    let e = eval(&OcctKernel, src).err().expect("an error");
    let hint = e.hint.to_lowercase();
    assert!(hint.contains("plane"), "names plane ends: {e}");
    assert!(hint.contains("lines and arcs"), "names the edge kinds: {e}");
}

/// The selection with the concave arc where the plate top meets the boss wall: the chain
/// changes from convex to concave. Either an error that names the tangent junction, or a
/// valid solid between the two bounds: at most the line strips removed (A), and less than
/// the body (the convex strips remove more than the concave round on the arc adds).
/// On the base OCCT's own fillet already gives a valid solid here (largest tolerance 0.12,
/// so no tolerance bound): this guards that the fallback does not change it.
#[test]
fn a_chain_through_the_junction_gives_a_solid_or_names_it() {
    let src = plate("0", "body.edges(min_z=5.9, max_z=6.1)");
    match eval(&OcctKernel, &src) {
        Err(e) => assert!(
            e.message.contains("tangent junction"),
            "names the tangent junction: {e}"
        ),
        Ok(m) => {
            assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid");
            let v = OcctKernel.volume(m.result()).unwrap();
            let pi = std::f64::consts::PI;
            let body = 100.0 * 25.0 * 6.0 + pi * 12.5 * 12.5 * 20.0 - 6.0 * pi * 12.5 * 12.5 / 2.0;
            assert!(v > 23158.35928436834 && v < body, "volume {v}");
        }
    }
}

/// T212 review check: corners cut by a short line. The rounds of the lines beside it reach
/// into each other's strip, but only where the round of the short line runs too.
#[test]
fn a_plate_with_chamfered_corners_rounds_up_to_the_wall() {
    // tangent_junction_rounds.py plate_on(12.5, 100, leg, True)
    for (leg, expected) in [(2, 23136.107477896476), (4, 23066.11885142242)] {
        let src = format!(
            "plate = extrude(polygon([[{leg}, -12.5], [100, -12.5], [100, 12.5], [{leg}, 12.5], [0, 12.5 - {leg}], [0, {leg} - 12.5]]), 6)\n\
             boss = cylinder(12.5, 20).move(100, 0, 0)\n\
             body = plate + boss\n\
             f = body.fillet({LINES}, 2)\n"
        );
        let v = solid_volume(&src);
        // 1e-8: a round at the nudged radius R·(1 - 1e-4) is off by 5e-7.
        assert!(
            (v - expected).abs() <= 1e-8 * expected,
            "leg {leg}: volume {v} vs {expected}"
        );
    }
}

/// A plate `width` wide between tangent sides, joined with a boss of that diameter.
fn narrow(width: f64, edges: &str) -> String {
    format!(
        "plate = extrude(rect(60, {width}).move(0, -{width} / 2), 6)\n\
         boss = cylinder({width} / 2, 20).move(60, 0, 0)\n\
         body = plate + boss\n\
         f = body.fillet({edges}, 2)\n"
    )
}

/// T212 review check: a strip exactly 2 radii wide; the two rounds meet in one line.
#[test]
fn a_plate_two_radii_wide_rounds_up_to_the_wall() {
    // tangent_junction_rounds.py plate_on(2, 60, 0, end_picked)
    assert_close(solid_volume(&narrow(4.0, LINES)), 1550.6194188748811);
    let sides = "body.edges(\"|X\", created_by=plate, min_z=5.9, max_z=6.1)";
    assert_close(solid_volume(&narrow(4.0, sides)), 1552.5191228225735);
}

/// T212 review check: on a narrower strip the rounds would leave a ridge.
#[test]
fn a_plate_narrower_than_two_radii_is_an_error() {
    for width in [3.0, 3.9] {
        if let Ok(m) = eval(&OcctKernel, &narrow(width, LINES)) {
            panic!(
                "width {width}: expected an error, got a solid of volume {}",
                OcctKernel.volume(m.result()).unwrap()
            );
        }
    }
}

/// T198: reproducer A with a slanted end at x = 0..10 (corners at 68.2° and 111.8°).
fn slanted(edges: &str) -> String {
    format!(
        "plate = extrude(polygon([[0, -12.5], [100, -12.5], [100, 12.5], [10, 12.5]]), 6)\n\
         boss = cylinder(12.5, 20).move(100, 0, 0)\n\
         body = plate + boss\n\
         f = body.fillet({edges}, 2)\n"
    )
}

/// T198: the two sides and the slanted end; the rounds meet at the slanted corners in a mitre.
#[test]
fn a_slanted_plate_rounds_up_to_the_wall() {
    // tangent_junction_rounds.py slanted(0.0); the model gives the build123d oracle of the
    // 0.1 inset plate (tangent_junction_slanted_nudged.py, 22303.62544508933) to 3e-11.
    assert_close(solid_volume(&slanted(LINES)), 22415.408379151424);
}

/// T198: only the two sides; both rounds end against the slanted end face.
#[test]
fn sides_that_end_against_a_slanted_face_round_up_to_the_wall() {
    // tangent_junction_rounds.py slanted_free(0.0)
    let edges = "body.edges(\"|X\", min_z=5.9, max_z=6.1)";
    assert_close(solid_volume(&slanted(edges)), 22436.86961605475);
}
