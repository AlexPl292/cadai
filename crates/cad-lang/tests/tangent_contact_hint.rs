//! T089 acceptance checks: the hint for a fillet at a tangent contact fits that contact.
//!
//! Provenance:
//! - Reproducer A (ModelMania 2014 Phase 2): a rounded-triangle hub (three R18 circles on a
//!   circle of radius 24, at 90, 210 and 330 degrees, joined by outer tangent lines) on a
//!   plate of radius 42. Each hub corner reaches 24 + 18 = 42, so it touches the plate rim
//!   from inside at (0, 42, 20) and (±42·cos 30°, -21, 20) = (±36.3731, -21, 20).
//!   A move along Z does not remove a contact whose normal lies in XY; a radius change does.
//! - Volume oracles: `tests/oracle/hub_corner_nudged.py` (build123d, `oracle/measure.py`):
//!   HUB_R=17.999 PLATE_R=42 → 97201.03782812261; HUB_R=18 PLATE_R=42.001 → 97206.5936276828.
//! - Reproducer B: a boss r10 at x = 50 on a box 60 wide touches the box side x = 60 at
//!   (60, 20, 20); the shared normal is +X, so a move along -X takes the boss off the side.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

fn hub(corner: &str, plate: &str) -> String {
    format!(
        "c1 = [0, 24]\n\
         c2 = [24 * cos(210), 24 * sin(210)]\n\
         c3 = [24 * cos(330), 24 * sin(330)]\n\
         tri = hull([circle({corner}, at=c1), circle({corner}, at=c2), circle({corner}, at=c3)])\n\
         hub = extrude(tri, 20)\n\
         plate = hub + cylinder({plate}, 3).move(0, 0, 20)\n\
         foot = plate.edges(min_z=19.9, max_z=20.1, created_by=hub)\n\
         f = plate.fillet(foot, 3)\n"
    )
}

fn boss(at: &str) -> String {
    format!(
        "plate = box(60, 40, 20)\n\
         boss = cylinder(10, 30).move({at})\n\
         j = plate + boss\n\
         f = j.fillet(j.edges(created_by=boss, max_z=20.1), 2)\n"
    )
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// The points written as "tangent contact at (x, y, z)" in `text`.
fn contacts(text: &str) -> Vec<[f64; 3]> {
    let key = "tangent contact at (";
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(key) {
        rest = &rest[i + key.len()..];
        let end = rest.find(')').expect("closing parenthesis");
        let v: Vec<f64> = rest[..end]
            .split(',')
            .map(|s| s.trim().parse().expect("number"))
            .collect();
        assert_eq!(v.len(), 3, "a point has 3 coordinates: {text}");
        out.push([v[0], v[1], v[2]]);
    }
    out
}

fn names(found: &[[f64; 3]], p: [f64; 3]) -> bool {
    found
        .iter()
        .any(|q| (0..3).all(|j| (q[j] - p[j]).abs() <= 0.01))
}

#[test]
fn round_in_round_contact_hints_a_radius_change() {
    let e = err(&hub("18", "42"));
    // `fillet` in `f = plate.fillet(foot, 3)` on line 8.
    assert_eq!((e.line, e.col), (8, 11), "{e}");
    let found = contacts(&e.to_string());
    for p in [
        [0.0, 42.0, 20.0],
        [36.3731, -21.0, 20.0],
        [-36.3731, -21.0, 20.0],
    ] {
        assert!(names(&found, p), "names the contact {p:?}: {e}");
    }
    assert!(
        !e.hint.contains(".move(0, 0, -0.001)"),
        "a Z move does not remove an XY contact: {e}"
    );
    assert!(
        e.hint.contains("17.999") || e.hint.contains("42.001"),
        "names a radius change of 0.001 on a touching round face: {e}"
    );
}

fn volume_like_oracle(src: &str, oracle: f64) {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
    let v = OcctKernel.volume(m.result()).unwrap();
    assert!((v - oracle).abs() <= 1e-6 * oracle, "{v} vs {oracle}");
}

#[test]
fn smaller_hub_corners_fillet_like_the_oracle() {
    volume_like_oracle(&hub("17.999", "42"), 97201.03782812261);
}

#[test]
fn larger_plate_fillets_like_the_oracle() {
    volume_like_oracle(&hub("18", "42.001"), 97206.5936276828);
}

#[test]
fn side_wall_contact_hints_a_move_along_its_normal() {
    let e = err(&boss("50, 20, 20"));
    assert!(
        names(&contacts(&e.to_string()), [60.0, 20.0, 20.0]),
        "names the contact: {e}"
    );
    assert!(
        e.hint.contains(".move(-0.001, 0, 0)"),
        "move along -X, the contact normal: {e}"
    );
    assert!(!e.hint.contains(".move(0, 0, -0.001)"), "not along Z: {e}");
}

#[test]
fn the_hinted_side_move_removes_the_contact() {
    if let Err(e) = eval(&OcctKernel, &boss("50 - 0.001, 20, 20")) {
        assert!(
            contacts(&e.to_string()).is_empty() && !e.to_string().contains("tangent contact"),
            "the contact is gone: {e}"
        );
    }
}

/// Review checks.
/// - A boss r5 at x = 35 on a plate with a hole r10 at x = 20 touches the hole wall from
///   outside at (30, 20, 20) (15 = 5 + 10). The hole wall is concave: a larger hole
///   (10.001) crosses the boss foot and the fillet still fails; a smaller one (9.999) takes
///   the wall off the boss (measured with `cad eval` during review: 9.999 valid,
///   10.001 fails).
/// - Two bosses touch two box sides with different normals (+X at (60, 20, 20), -Y at
///   (25, 0, 20)): no single move removes both, and each needs its own direction.
fn hole_boss(hole: &str) -> String {
    format!(
        "plate = box(60, 40, 20) - cylinder({hole}, 20).move(20, 20, 0)\n\
         boss = cylinder(5, 30).move(35, 20, 20)\n\
         j = plate + boss\n\
         f = j.fillet(j.edges(created_by=boss, max_z=20.1), 1)\n"
    )
}

#[test]
fn a_boss_touching_a_hole_wall_hints_a_smaller_hole() {
    let e = err(&hole_boss("10"));
    assert!(
        names(&contacts(&e.to_string()), [30.0, 20.0, 20.0]),
        "names the contact: {e}"
    );
    assert!(
        !e.hint.contains("10.001"),
        "a larger hole crosses the boss: {e}"
    );
    assert!(
        e.hint.contains("9.999"),
        "the hole radius 0.001 smaller: {e}"
    );
    let m = eval(&OcctKernel, &hole_boss("9.999")).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
}

#[test]
fn contacts_with_different_plane_normals_get_a_move_each() {
    let e = err("plate = box(60, 40, 20)\n\
                 b1 = cylinder(10, 30).move(50, 20, 20)\n\
                 b2 = cylinder(10, 30).move(25, 10, 20)\n\
                 j = plate + b1 + b2\n\
                 f = j.fillet(j.edges(min_z=19.9, max_z=20.1, min_y=0.5, max_y=39.5, \
                 max_x=59.5, min_x=0.5), 2)\n");
    let found = contacts(&e.to_string());
    assert!(names(&found, [60.0, 20.0, 20.0]), "{e}");
    assert!(names(&found, [25.0, 0.0, 20.0]), "{e}");
    assert!(e.hint.contains(".move(-0.001, 0, 0)"), "move off +X: {e}");
    assert!(e.hint.contains(".move(0, 0.001, 0)"), "move off -Y: {e}");
}
