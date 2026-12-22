//! T232 acceptance checks: shell of a block with a shallow recess, open at the bottom.
//! A recess that runs off an edge makes a side face non-convex; a recess inside the top
//! face puts a floor 2 below the top, so the cavity must step down under it.
//!
//! Provenance of expected values (cadai builds arc joins, thickness 2.4):
//! - Notch (10 × 10 × 2 box through the +X side of the 54 × 90 × 60 block): analytic
//!   291460 − 49.2·85.2·57.6 + R, R = ∫ over d ∈ [0.4, 2.4] of (46 + 19.2ρ + (π/2)ρ²),
//!   ρ = √(2.4² − d²) = 50181.419; build123d `offset(kind=Kind.ARC)` via `oracle/measure.py`
//!   50181.41930482498.
//! - Round recess off the edge (`cylinder(8, 2).move(25, 0, 58)`): build123d
//!   `offset(kind=Kind.ARC)` via `oracle/measure.py` 50171.61218550296.
//! - Speaker-wall-mount shape (wedge with two Ø16 × 2 recesses): build123d `Kind.ARC`
//!   58410.7510 (BRepGProp), `oracle/measure.py` 58410.7502.
//! - Control, recess inside the top (`cylinder(8, 2).move(0, 0, 58)`): analytic
//!   54·90·60 − π·8²·2 − 49.2·85.2·57.6 + ∫ over d ∈ [0.4, 2.4] of π(8 + ρ)² (the cavity
//!   keeps 2.4 from the recess floor and wall) = 49747.892 + 603.271 = 50351.163 (midpoint
//!   rule, 200000 steps); build123d `Kind.ARC` via `oracle/measure.py` 50351.16287365463.
//! - Control, the wedge without the recesses: build123d `Kind.ARC` 58508.304.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const BLOCK: &str = "box(54, 90, 60, center=false).move(-27, -60, 0)";

const SPEAKER: &str = "nx = 110 / 190\n\
     ny = -50 / 190\n\
     nz = 146.63 / 190\n\
     hl = sqrt(nx * nx + nz * nz)\n\
     pl = plane(origin=[0, 0, 75.3], normal=[nx, ny, nz], x_dir=[nz / hl, 0, -nx / hl])\n\
     base = box(54, 90, 200).move(-27, -60, 0).edges(\"|Z\").fillet(6)\n\
     wedge = base - extrude(rect(600, 600, center=true, plane=pl), 300)\n\
     rec = group([extrude(circle(8, at=[32, 25], plane=pl), -2), \
     extrude(circle(8, at=[-32, 25], plane=pl), -2)])\n";

fn volume_of(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{src}\n{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid solid");
    assert_eq!(
        OcctKernel.metrics(m.result()).unwrap().solids,
        1,
        "one solid"
    );
    OcctKernel.volume(m.result()).unwrap()
}

fn assert_rel(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs(),
        "got {got}, expected {want}"
    );
}

fn recessed(tool: &str) -> String {
    format!("result = ({BLOCK} - {tool}).faces(\"<Z\").shell(2.4)\n")
}

#[test]
fn notch_through_a_side_shells() {
    let src = recessed("box(10, 10, 2, center=false).move(20, -5, 58)");
    assert_rel(volume_of(&src), 50181.41930482498);
}

#[test]
fn round_recess_off_an_edge_shells() {
    assert_rel(
        volume_of(&recessed("cylinder(8, 2).move(25, 0, 58)")),
        50171.61218550296,
    );
}

#[test]
fn speaker_wall_mount_shape_shells() {
    let src = format!("{SPEAKER}result = (wedge - rec).faces(\"<Z\").shell(2.4)\n");
    assert_rel(volume_of(&src), 58410.7502);
}

#[test]
fn recess_inside_the_top_keeps_the_wall_under_its_floor() {
    assert_rel(
        volume_of(&recessed("cylinder(8, 2).move(0, 0, 58)")),
        50351.16287365463,
    );
}

#[test]
fn wedge_without_recesses_keeps_its_shell() {
    let src = format!("{SPEAKER}result = wedge.faces(\"<Z\").shell(2.4)\n");
    assert_rel(volume_of(&src), 58508.304);
}
