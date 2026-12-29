//! T223 acceptance checks: the rim of a pocket or window with sharp corners is rounded where
//! it runs into a wall. The rounds of two rim lines meet at a sharp inner corner in a mitre.
//!
//! Provenance of the volumes: `tests/oracle/sharp_pocket_corner.py` (analytic formulas, each
//! by two integrations that agree to 1e-9, no CAD kernel). Its mitre at 60 and 120 degrees
//! also equals OCCT's own fillet of a pocket with no wall near, to 1e-8.

use cad_kernel::step_check::step_roundtrip;
use cad_kernel::{GeomKind, Kernel, OcctKernel};
use cad_lang::{eval, LangError, Model};

type Part = Model<<OcctKernel as Kernel>::Shape>;

/// A slot, z >= 3, cut through the foot round (radius `foot`) of a tower up to its wall
/// x = 20. `profile`: the outline of the slot, in x from 20.
fn slot(foot: f64, profile: &str) -> String {
    format!(
        "b = box(60, 40, 10) + box(20, 40, 22)\n\
         f = b.edges(\"|Y\", min_x=19, max_x=21, min_z=9, max_z=11).fillet({foot})\n\
         pk = extrude({profile}, 20).move(0, 0, 3)\n\
         p = f - pk\n"
    )
}

/// The R1 round of the rim of the slot in `src`.
fn slot_rim(src: &str) -> String {
    format!(
        "{src}result = p.edges(convex=true, min_x=19.9, max_x=54, min_y=15.9, max_y=24.1, min_z=9.9, max_z=13.1).fillet(1)\n"
    )
}

const RECT: &str = "rect(30, 8).move(20, 16)";

/// The window of `round_wall_any_angle.rs` with the outline `profile`: an arm whose bottom
/// face z = -25 is tangent to a ring R25, and a window that ends at the ring wall.
fn window(profile: &str, edges: &str) -> String {
    format!(
        "ring = extrude(circle(25, plane=XZ), 30, symmetric=true)\n\
         arm = extrude(circle(15, at=[-50.5, 0]) + rect(50.5, 30).move(-50.5, -15), 15).move(0, 0, -25)\n\
         win = extrude({profile}, 17).move(0, 0, -26) - extrude(circle(25, plane=XZ), 32, symmetric=true)\n\
         solid = ring + arm - win\n\
         top = solid.edges(created_by=win, convex=true, min_z=-10.5)\n\
         bottom = solid.edges(created_by=win, max_z=-24.9, max_x=-1)\n\
         result = ({edges}).fillet(2)\n"
    )
}

const SHARP_WINDOW: &str = "rect(30, 14).move(-30, -7)";

fn model(src: &str) -> Part {
    eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected a solid: {e}\n{src}"))
}

fn error(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(m) => panic!(
            "expected an error, got a solid of volume {}\n{src}",
            OcctKernel.volume(m.result()).unwrap()
        ),
        Err(e) => e,
    }
}

/// The result of `src` is one valid tight solid with the volume `expected`, which meshes and
/// passes the STEP round trip.
fn check(name: &str, src: &str, expected: f64) -> Part {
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
    let mesh = OcctKernel.mesh(m.result(), 0.05).expect("mesh");
    assert!(!mesh.triangles.is_empty(), "empty mesh\n{src}");
    let path = std::env::temp_dir().join(format!("t223-{name}-{}.step", std::process::id()));
    OcctKernel.export_step(m.result(), &path).expect("export");
    let checked = step_roundtrip(&OcctKernel, m.result(), &path);
    let _ = std::fs::remove_file(&path);
    if let Err(e) = checked {
        panic!("STEP round trip: {e}\n{src}");
    }
    m
}

/// Kinds of the faces that carry the tag `result`: (cylinders, tori, all).
fn rounds(m: &Part) -> (usize, usize, usize) {
    let faces = OcctKernel.faces(m.result()).expect("faces");
    let tagged: Vec<_> = faces
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "result"))
        .collect();
    let of = |kind| tagged.iter().filter(|f| f.kind == kind).count();
    (of(GeomKind::Cylinder), of(GeomKind::Torus), tagged.len())
}

/// Three lines (cylinder rounds) and the two arcs over the foot round (torus rounds).
#[test]
fn a_slot_through_a_foot_round_rounds() {
    let m = check("foot2", &slot_rim(&slot(2.0, RECT)), 31932.441299613605);
    assert_eq!(rounds(&m), (3, 2, 5), "the rounds carry the tag");
    let m = check("foot3", &slot_rim(&slot(3.0, RECT)), 31966.609505357246);
    assert_eq!(rounds(&m), (3, 2, 5), "the rounds carry the tag");
}

#[test]
fn the_rims_of_a_sharp_window_round_up_to_the_ring() {
    let m = check("top", &window(SHARP_WINDOW, "top"), 76641.86362847494);
    assert_eq!(rounds(&m), (3, 0, 3), "the rounds carry the tag");
    check("bottom", &window(SHARP_WINDOW, "bottom"), 76610.15148466984);
    let m = check(
        "both",
        &window(SHARP_WINDOW, "bottom + top"),
        76584.08238105809,
    );
    assert_eq!(rounds(&m), (6, 0, 6), "the rounds carry the tag");
}

#[test]
fn one_sharp_and_one_rounded_corner_round() {
    let one = "fillet2d(rect(30, 14), 2, at=[[0, 0]]).move(-30, -7)";
    check("one-top", &window(one, "top"), 76655.64119345156);
    check("one-bottom", &window(one, "bottom"), 76623.92904964647);
    check("one-both", &window(one, "bottom + top"), 76598.76140081519);
    let one = "fillet2d(rect(30, 8), 3, at=[[30, 8]]).move(20, 16)";
    check("one-slot", &slot_rim(&slot(2.0, one)), 31946.258112960215);
}

/// The far end of the slot is slanted: a corner of 60 degrees at y = 16 and one of 120
/// degrees at y = 24. A solid must have the mitres of these angles.
#[test]
fn corners_of_60_and_120_degrees_have_the_mitre_of_the_angle() {
    let slanted = "polygon([[20, 16], [50, 16], [50 - 8 / sqrt(3), 24], [20, 24]])";
    check(
        "slanted",
        &slot_rim(&slot(2.0, slanted)),
        32062.463708793468,
    );
}

/// Something else in the mitre beyond the corner (50, 16): a closed void, a pin on the top
/// face, and a second pocket whose corner (50.6, 15.4) comes nearer than the two rounds
/// need (they would leave a ridge). No solid is returned there, while the slot alone rounds.
#[test]
fn a_mitre_does_not_swallow_a_void_or_undercut_a_pin_or_leave_a_ridge() {
    check("alone", &slot_rim(&slot(2.0, RECT)), 31932.441299613605);
    for (change, max_x, min_y) in [
        (
            "p = f - pk - cylinder(0.05, 0.1).move(50.15, 15.85, 9.7)",
            54.0,
            15.9,
        ),
        (
            "p = f - pk + cylinder(0.1, 4).move(50.7, 15.3, 9)",
            54.0,
            15.9,
        ),
        ("p = f - pk - box(5, 5, 20).move(50.6, 10.4, 3)", 56.0, 10.3),
    ] {
        let part = slot(2.0, RECT).replace("p = f - pk", change);
        assert!(OcctKernel
            .is_valid(model(&format!("{part}result = p\n")).result())
            .unwrap());
        error(&format!(
            "{part}result = p.edges(convex=true, min_x=19.9, max_x={max_x}, min_y={min_y}, max_y=24.1, min_z=9.9, max_z=12.1).fillet(1)\n"
        ));
    }
}

/// Points written as `(x, y, z)` in `text`.
fn points(text: &str) -> Vec<[f64; 3]> {
    text.split('(')
        .skip(1)
        .filter_map(|s| {
            let v: Vec<f64> = s
                .split(')')
                .next()?
                .split(',')
                .map(|p| p.trim().parse::<f64>())
                .collect::<Result<_, _>>()
                .ok()?;
            <[f64; 3]>::try_from(v).ok()
        })
        .collect()
}

/// `text` names each of `expected` in its sentence about corners.
fn names_corners(e: &LangError, expected: &[[f64; 3]]) {
    let text = e.to_string();
    let found = points(
        text.split("Corner: ")
            .nth(1)
            .unwrap_or_else(|| panic!("no corner named: {e}")),
    );
    for c in expected {
        assert!(
            found
                .iter()
                .any(|p| (0..3).all(|i| (p[i] - c[i]).abs() <= 1e-3)),
            "corner {c:?} not named: {e}"
        );
    }
}

/// Corners where the construction makes no mitre: the pocket ends in an arc that meets its
/// sides at an angle, or in a wall that leans out. The error names the corners and the wall.
#[test]
fn the_error_names_a_corner_that_blocks_the_round() {
    // The end is the arc R40 around (10, 0): at y = ±7, x = 10 - sqrt(1600 - 49).
    let round_end = "(rect(30, 14).move(-30, -7) & circle(40, at=[10, 0]))";
    let x = 10.0 - (1600.0_f64 - 49.0).sqrt();
    let e = error(&window(round_end, "top"));
    assert!(e.message.contains("cylinder face radius 25"), "wall: {e}");
    names_corners(&e, &[[x, -7.0, -10.0], [x, 7.0, -10.0]]);
    let e = error(&window(round_end, "bottom"));
    assert!(e.message.contains("tangent junction"), "junction: {e}");
    names_corners(&e, &[[x, -7.0, -25.0], [x, 7.0, -25.0]]);

    // The end wall is the plane x = 50 + (z - 10) / 2.
    let leaning = slot(2.0, RECT).replace(
        "pk = extrude(rect(30, 8).move(20, 16), 20).move(0, 0, 3)",
        "pk = extrude(polygon([[20, 3], [46.5, 3], [56.5, 23], [20, 23]], plane=XZ), 8, symmetric=true).move(0, 20, 0)",
    );
    let e = error(&slot_rim(&leaning));
    names_corners(&e, &[[50.0, 16.0, 10.0], [50.0, 24.0, 10.0]]);
    // The sketch of this pocket is its side view, which has no such corner to round.
    assert!(
        !e.hint.contains("fillet2d"),
        "a way out that does not exist: {e}"
    );

    // A wall error without such a corner does not speak of one: a pocket rim R20 that ends
    // at a spherical hub (round_end_wall.rs).
    let e = error(
        "plate = extrude(rect(80, 80, center=true), 12)\n\
         p0 = plate - extrude(circle(20, at=[18, 0]).move(0, 0, 3), 30)\n\
         hub = sphere(14.212670403551895).move(0, 0, 3) & box(40, 40, 9, center=true).move(0, 0, 7.5)\n\
         p = p0 + hub\n\
         result = p.edges(min_z=11.5, radius=20).fillet(1)\n",
    );
    assert!(e.message.contains("sphere"), "{e}");
    assert!(!e.to_string().contains("Corner: "), "{e}");
}

/// The way out that the error proposes: the corners rounded in the profile.
#[test]
fn the_way_out_of_the_corner_error_works() {
    let round_end = "(rect(30, 14).move(-30, -7) & circle(40, at=[10, 0]))";
    let e = error(&window(round_end, "top"));
    assert!(e.hint.contains("fillet2d"), "{e}");
    // `at=` is in the coordinates of the plane the profile was drawn on (XY); the in-plane
    // `move` does not change them (T298). The corners: circle r 40 at (10, 0) meets y = ±7 at
    // x = 10 − √(1600 − 49).
    let rounded = "fillet2d(rect(30, 14).move(-30, -7) & circle(40, at=[10, 0]), 2, at=[[10 - sqrt(1551), -7], [10 - sqrt(1551), 7]])";
    let m = model(&window(rounded, "top"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
}
