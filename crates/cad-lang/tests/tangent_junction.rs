//! T077 acceptance checks: a fillet whose edges run into a tangent junction says so.
//!
//! Provenance:
//! - Plate 100 × 25 × 6 (y -12.5..12.5) joined with a boss cylinder r12.5 at (100, 0): the
//!   plate sides are tangent to the boss wall along x = 100, y = ±12.5. The convex plate top
//!   edges continue smoothly into the concave arc where the plate top meets the boss. OCCT
//!   (build123d too) fails the R2 fillet of the top edges at every radius tried (2 to 0.05).
//! - Hull form: the lines of `hull([circle(30), circle(12.5, at=[125, 0])])` touch the small
//!   circle at (125 + 12.5 s, ±12.5 sqrt(1 - s²)), s = (30 - 12.5) / 125 (tangent line of
//!   two circles).
//! - Plate 0.001 narrower per side: its side meets the boss at acos(12.499 / 12.5) = 0.7°;
//!   the fillet fails at every radius too (2, 0.2, 0.05). The junction lies at
//!   x = 100 - sqrt(12.5² - 12.499²) = 99.842.
//! - Plate 0.1 narrower per side (7.3°): the fillet works. Volume oracle:
//!   `tests/oracle/tangent_junction_nudged.py` (build123d, `oracle/measure.py`):
//!   23040.586874420685.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

/// Reproducer A with the plate `inset` narrower on each side.
fn plate(inset: &str) -> String {
    format!(
        "plate = extrude(rect(100, 25 - 2 * {inset}, plane=plane([0, -12.5 + {inset}, 0], Z)), 6)\n\
         boss = cylinder(12.5, 20).move(100, 0, 0)\n\
         body = plate + boss\n\
         f = body.fillet(body.edges(created_by=plate, min_z=5.9, max_z=6.1, type=\"line\"), 2)\n"
    )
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

/// The points written as "tangent junction at (x, y, z)" in `text`.
fn junctions(text: &str) -> Vec<[f64; 3]> {
    let key = "tangent junction at (";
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

/// The message names a junction near one of `places`, and every named junction is near one.
fn assert_names_junction(e: &LangError, places: &[[f64; 3]], tol: f64) {
    let found = junctions(&e.message);
    assert!(!found.is_empty(), "names the tangent junction: {e}");
    let near = |p: &[f64; 3]| {
        places
            .iter()
            .any(|q| (0..3).all(|j| (p[j] - q[j]).abs() <= tol))
    };
    for p in &found {
        assert!(near(p), "junction {p:?} is not at {places:?}: {e}");
    }
}

fn assert_junction_hint(e: &LangError) {
    let hint = e.hint.to_lowercase();
    assert!(!hint.contains("smaller radius"), "no radius advice: {e}");
    assert!(hint.contains("radius"), "says no radius helps: {e}");
    assert!(hint.contains("0.1"), "names the 0.1 narrower face: {e}");
    assert!(hint.contains("narrower"), "names the narrower face: {e}");
}

#[test]
fn fillet_into_a_tangent_junction_names_it() {
    let e = err(&plate("0"));
    // `fillet` starts at column 10 of line 4 (counted with awk).
    assert_eq!((e.line, e.col), (4, 10), "{e}");
    assert_names_junction(&e, &[[100.0, 12.5, 6.0], [100.0, -12.5, 6.0]], 0.01);
    assert_junction_hint(&e);
}

#[test]
fn fillet_of_a_hull_arm_into_its_boss_names_the_junction() {
    let src = "plate = extrude(hull([circle(30), circle(12.5, at=[125, 0])]), 6)\n\
               boss = cylinder(12.5, 20).move(125, 0, 0)\n\
               body = plate + boss\n\
               f = body.fillet(body.edges(min_z=5.9, max_z=6.1) - body.edges(created_by=boss), 2)\n";
    let e = err(src);
    assert_eq!((e.line, e.col), (4, 10), "{e}");
    let s: f64 = 17.5 / 125.0;
    let (x, y) = (125.0 + 12.5 * s, 12.5 * (1.0 - s * s).sqrt());
    assert_names_junction(&e, &[[x, y, 6.0], [x, -y, 6.0]], 0.01);
    assert_junction_hint(&e);
}

#[test]
fn fillet_into_a_nearly_tangent_junction_names_it() {
    let e = err(&plate("0.001"));
    assert_eq!((e.line, e.col), (4, 10), "{e}");
    assert_names_junction(&e, &[[100.0, 12.5, 6.0], [100.0, -12.5, 6.0]], 0.2);
    assert_junction_hint(&e);
}

#[test]
fn the_plate_made_narrower_fillets_like_the_oracle() {
    let m = eval(&OcctKernel, &plate("0.1")).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
    let v = OcctKernel.volume(m.result()).unwrap();
    let oracle = 23040.586874420685;
    assert!((v - oracle).abs() <= 1e-6 * oracle, "{v} vs {oracle}");
}

#[test]
fn a_fillet_failure_without_a_junction_does_not_mention_one() {
    for src in [
        // Step 2 high under a radius 3 (T065 fixture).
        "base = box(40, 20, 10)\ns = base + box(10, 20, 2).move(0, 0, 10)\n\
         r = s.edges(\"|Y\", min_x=9).fillet(3)\n",
        // One edge of a 10 mm cube with radius 11: wider than both faces.
        "b = box(10, 10, 10)\nr = b.edges(\"|Z\", max_x=1, max_y=1).fillet(11)\n",
    ] {
        let e = err(src);
        let text = format!("{} {}", e.message, e.hint).to_lowercase();
        assert!(!text.contains("junction"), "no false alarm: {e}");
    }
}

#[test]
fn a_fillet_next_to_smooth_edges_still_works() {
    let src =
        "b = box(40, 20, 10)\nr3 = b.edges(\"|Z\").fillet(3)\nr = r3.edges(\">Z\").fillet(1)\n";
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
}

#[test]
fn spec_and_skill_name_the_tangent_junction() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    assert!(
        spec.contains("tangent junction"),
        "grammar/cad.ebnf does not name the tangent junction"
    );
    let skill = include_str!("../../../skills/cadai-modeling/SKILL.md");
    assert!(
        skill.contains("tangent junction"),
        "the modeling skill does not name the tangent junction"
    );
}

/// Review check. The inset that works grows with the boss radius (the side must meet the
/// boss at about 7° or more, acos((r - d) / r)): with r = 25 a plate 0.1 narrower per side
/// still fails at every radius, 0.25 (1% of r) works; with r = 50, 0.5 works (`cad eval`).
///
/// The r = 25, 0.1 failure is a stock OCCT defect: the side meets the boss at
/// acos(24.9 / 25) = 5.1°, under the 0.1 rad that OCCT's fillet builder takes as smooth. The
/// patched build (patch 0003, T159) rounds it (valid, largest tolerance 1.2e-7), so that error
/// check runs only on stock OCCT.
fn plate_on_boss(r: f64, inset: f64) -> String {
    format!(
        "plate = extrude(rect(100, 2 * {r} - 2 * {inset}, plane=plane([0, -{r} + {inset}, 0], Z)), 6)\n\
         boss = cylinder({r}, 20).move(100, 0, 0)\n\
         body = plate + boss\n\
         f = body.fillet(body.edges(created_by=plate, min_z=5.9, max_z=6.1, type=\"line\"), 2)\n"
    )
}

#[test]
fn the_advice_scales_with_the_boss_radius() {
    let info = cad_kernel::occt::info();
    if info.patched && info.version == "7.9.3" {
        eprintln!("skipped the r = 25, 0.1 error: the patched OCCT rounds it (T159)");
    } else {
        let e = err(&plate_on_boss(25.0, 0.1));
        assert!(!junctions(&e.message).is_empty(), "names the junction: {e}");
        assert!(
            e.hint.contains("boss radius"),
            "the inset depends on the boss radius: {e}"
        );
    }
    for (r, inset) in [(25.0, 0.25), (50.0, 0.5)] {
        let m = eval(&OcctKernel, &plate_on_boss(r, inset))
            .unwrap_or_else(|e| panic!("r {r}, inset {inset}: {e}"));
        assert!(OcctKernel.is_valid(m.result()).unwrap());
    }
}

/// T159 review check: on the patched build (patch 0003) the side that meets the boss at
/// 5.1° rounds; the result is valid with largest tolerance <= 1e-3.
#[test]
fn a_5_degree_junction_rounds_on_the_patched_build() {
    let info = cad_kernel::occt::info();
    if !(info.patched && info.version == "7.9.3") {
        eprintln!("skipped: needs the patched OCCT 7.9.3 (CADAI_OCCT=local), linked {info:?}");
        return;
    }
    let m = eval(&OcctKernel, &plate_on_boss(25.0, 0.1))
        .unwrap_or_else(|e| panic!("r 25, inset 0.1: expected a solid: {e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid");
    let tol = OcctKernel.max_tolerance(m.result()).expect("tolerance");
    assert!(tol <= 1e-3, "largest tolerance {tol}");
}
