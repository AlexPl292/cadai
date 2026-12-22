//! T212 acceptance checks: the rim of a window that ends at a ring wall is rounded up to the
//! wall, at any angle between the wall and the rim, also next to a tangent junction.
//!
//! Provenance of the volumes: `tests/oracle/round_wall_window.py` (analytic formulas, each
//! by two integrations that agree to 1e-9; no CAD kernel). The round of a rim removes its
//! corner section (area 4 - π for R2) along the two side lines up to the ring wall, the end
//! line and the two R2 corner arcs (Pappus).

use cad_kernel::{GeomKind, Kernel, OcctKernel};
use cad_lang::{eval, Model};

/// Ring R25 along Y, an arm 15 high from z = `z0`, a window that ends at the ring wall.
/// With `z0` = -25 the arm's bottom face is tangent to the ring.
fn window(z0: f64) -> String {
    format!(
        "ring = extrude(circle(25, plane=XZ), 30, symmetric=true)\n\
         arm = extrude(circle(15, at=[-50.5, 0]) + rect(50.5, 30).move(-50.5, -15), 15).move(0, 0, {z0})\n\
         win = extrude(fillet2d(rect(30, 14), 2, at=[[0, 0], [0, 14]]).move(-30, -7), 17).move(0, 0, {z0} - 1) - extrude(circle(25, plane=XZ), 32, symmetric=true)\n\
         solid = ring + arm - win\n\
         bottom = solid.edges(created_by=win, max_z={z0} + 0.1, max_x=-1)\n\
         top = solid.edges(created_by=win, convex=true, min_z={z0} + 14.5)\n"
    )
}

fn model(src: &str) -> Model<<OcctKernel as Kernel>::Shape> {
    eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected a solid: {e}\n{src}"))
}

/// The result of `src` is one valid tight solid with the volume `expected`.
fn check(src: &str, expected: f64) {
    let m = model(src);
    let metrics = OcctKernel.metrics(m.result()).expect("metrics");
    assert!(metrics.valid && metrics.solids == 1, "{metrics:?}\n{src}");
    let tol = OcctKernel.max_tolerance(m.result()).expect("tolerance");
    assert!(tol <= 1e-3, "largest tolerance {tol}\n{src}");
    let v = metrics.volume;
    assert!(
        (v - expected).abs() <= 1e-6 * expected,
        "volume {v} vs {expected} (diff {})\n{src}",
        v - expected
    );
}

fn fillet(z0: f64, edges: &str) -> String {
    format!("{}result = ({edges}).fillet(2)\n", window(z0))
}

#[test]
fn the_rim_at_the_tangent_junction_rounds() {
    check(&fillet(-25.0, "bottom"), 76637.7066146231);
}

#[test]
fn the_rim_that_meets_the_ring_at_an_angle_rounds() {
    check(&fillet(-25.0, "top"), 76669.41875842819);
}

#[test]
fn both_rims_round_in_one_statement() {
    check(&fillet(-25.0, "bottom + top"), 76613.44042057228);
}

#[test]
fn rims_without_a_tangent_junction_round() {
    check(&fillet(-20.0, "bottom"), 75570.63321001499);
    check(&fillet(-20.0, "top"), 75585.79244693136);
    check(&fillet(-20.0, "bottom + top"), 75549.26416775577);
}

/// Per rim: three lines (cylinder rounds) and two corner arcs (torus rounds).
#[test]
fn the_rounds_carry_the_tag_of_the_statement() {
    let m = model(&fillet(-25.0, "bottom + top"));
    let faces = OcctKernel.faces(m.result()).expect("faces");
    let rounds: Vec<_> = faces
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "result"))
        .collect();
    let of = |kind| rounds.iter().filter(|f| f.kind == kind).count();
    assert_eq!(of(GeomKind::Cylinder), 6, "{rounds:?}");
    assert_eq!(of(GeomKind::Torus), 4, "{rounds:?}");
    assert_eq!(rounds.len(), 10, "only the rounds: {rounds:?}");
}

/// The two concave edges between the window walls and the ring run out to zero thickness at
/// the tangent line. Either they are rounded too, or the error names them and the way out it
/// proposes works.
#[test]
fn the_concave_edges_at_the_ring_round_or_are_named() {
    let concave = "solid.edges(created_by=win, radius=25)";
    match eval(
        &OcctKernel,
        &fillet(-25.0, &format!("bottom + top + {concave}")),
    ) {
        Ok(m) => assert!(OcctKernel.is_valid(m.result()).unwrap()),
        Err(e) => {
            let text = e.to_string();
            let named = text
                .split("Leave out: ")
                .nth(1)
                .unwrap_or_else(|| panic!("names the edges to leave out: {e}"));
            assert!(named.starts_with("2 edges [circle (radius 25)"), "{e}");
            assert!(
                e.hint.contains("& solid.edges(convex=true)"),
                "proposes the edges that work: {e}"
            );
            check(
                &fillet(
                    -25.0,
                    &format!("(bottom + top + {concave}) & solid.edges(convex=true)"),
                ),
                76613.44042057228,
            );
        }
    }
}

/// The round of an edge beside the ring that crosses the extension of the ring wall stays
/// whole: only the rounds that end at a wall are cut off there.
#[test]
fn a_round_across_the_extension_of_the_wall_stays_whole() {
    let src = window(-25.0).replace("plane=XZ), 30, symmetric", "plane=XZ), 20, symmetric")
        + "part = solid - cylinder(1.2, 5).move(-sqrt(525), 12.5, -13)\n\
           rims = part.edges(created_by=win, convex=true, min_z=-10.5, max_x=-20) + part.edges(radius=1.2, min_z=-10.5)\n\
           result = rims.fillet(1)\n";
    // round_wall_window.py recess()
    check(&src, RECESS);
}

/// Volume of `recess()` in round_wall_window.py.
const RECESS: f64 = 59514.473191418;

/// Rounds that overlap across a strip narrower than 2 radii would leave a ridge between
/// them, not two rounds: the slanted top of a rib (3 wide, R2) that ends at two plane walls.
#[test]
fn rounds_that_overlap_across_a_strip_are_an_error() {
    for width in [3.0, 3.9] {
        let src = format!(
            "plate = box(40, 20, 5).move(0, -12, -5)\n\
             rib = extrude(polygon([[5, 0], [35, 0], [5, 20]], plane=XZ), {width})\n\
             part = plate + rib + box(5, 20, 25).move(0, -12, 0)\n\
             result = part.edges(created_by=rib, min_x=5.5, min_z=0.5, max_z=19.5).fillet(2)\n"
        );
        if let Ok(m) = eval(&OcctKernel, &src) {
            panic!(
                "width {width}: expected an error, got a solid of volume {}",
                OcctKernel.volume(m.result()).unwrap()
            );
        }
    }
}

/// Something else inside or on the corner that a round removes: a closed void beside the
/// window wall, and a pin that stands on the arm top over the round. The round is not made
/// around or under it.
#[test]
fn a_round_does_not_swallow_a_void_or_undercut_a_pin() {
    for change in [
        "- cylinder(0.15, 3).rotate(90, Y).move(-28, 7.3, -10.3)",
        "+ cylinder(0.3, 4).move(-25.5, 8, -11)",
    ] {
        let part = format!("{}part = solid {change}\n", window(-25.0));
        let edges = "part.edges(created_by=win, convex=true, min_z=-10.5, max_x=-20)";
        assert!(OcctKernel
            .is_valid(model(&format!("{part}result = part\n")).result())
            .unwrap());
        if let Ok(m) = eval(&OcctKernel, &format!("{part}result = {edges}.fillet(2)\n")) {
            panic!(
                "{change}: expected the fillet error, got a solid of volume {}",
                OcctKernel.volume(m.result()).unwrap()
            );
        }
    }
}
