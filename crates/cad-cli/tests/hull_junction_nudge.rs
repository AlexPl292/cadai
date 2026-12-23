//! T243 acceptance checks: a fillet that reaches a tangent junction only by tangent
//! propagation (no selected edge ends there) names a narrowing of 0.001, not 1% of the boss
//! radius; a selection that holds the convex edge at the junction keeps the 1% rule.
//!
//! Provenance:
//! - Reproducer R (ModelMania 2013 P1, reduced): the R1.5 corner rounds of the 4 vertical
//!   pocket corners at the bosses propagate along the rim round and the arm top/boss arc to
//!   the outer points where the hull sides touch the bosses. build123d fails the same fillet
//!   on cadai's STEP of `body` at nominal geometry ("Failed creating a fillet with radius of
//!   1.5 on 1 of 4 edges").
//! - The hull circles of `plan` 0.001 smaller (the pocket from the nominal hull): build123d
//!   rounds the same 4 edges on cadai's STEP of that `body`
//!   (`crates/cad-lang/tests/oracle/hull_corner_nudged.py`, `oracle/measure.py`): result
//!   36478.09504889292, base 36385.09008548019, so the corner rounds add
//!   CORNER_MATERIAL = 93.00496341273538.
//! - The narrowing itself changes `body` by about 1.5 (0.004 % of V(body)), inside the
//!   0.01 % tolerance of the acceptance criterion.

use std::path::Path;
use std::process::Command;

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const BODY: &str = "b0 = circle(10)\n\
     b1 = circle(20, at=[70, 0])\n\
     plan = hull([b0, b1], radius=80)\n\
     arm = extrude(plan, 12)\n\
     pocketed = arm.pocket(offset2d(plan, -3).move(0, 0, 12), 9)\n\
     rim = pocketed.edges(created_by=pocketed, min_z=11.5).fillet(1.5)\n\
     body = rim + extrude(b0 + b1, 20)\n";

const CORNERS: &str = "result = body.edges(\"|Z\", created_by=pocketed).fillet(1.5)\n";

/// Corner round material of the narrowed R (build123d oracle, see the module doc).
const CORNER_MATERIAL: f64 = 36478.09504889292 - 36385.09008548019;

fn reproducer() -> String {
    format!("{BODY}{CORNERS}")
}

/// R with the hull circles of `plan` `d` smaller; the pocket still from the nominal hull.
fn narrowed(d: &str) -> String {
    reproducer()
        .replace(
            "plan = hull([b0, b1], radius=80)",
            &format!("plan = hull([circle(10 - {d}), circle(20 - {d}, at=[70, 0])], radius=80)"),
        )
        .replace(
            "offset2d(plan, -3)",
            "offset2d(hull([b0, b1], radius=80), -3)",
        )
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// The smallest narrowing (a number right after `r - `) that the hint names.
fn named_narrowing(hint: &str) -> Option<f64> {
    hint.split("r - ")
        .skip(1)
        .filter_map(|rest| {
            let n: String = rest
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            n.parse::<f64>().ok()
        })
        .reduce(f64::min)
}

#[test]
fn propagated_junction_hint_names_a_small_narrowing() {
    let e = err(&reproducer());
    // `fillet` starts at column 48 of line 8 (counted with awk).
    assert_eq!((e.line, e.col), (8, 48), "{e}");
    assert!(e.message.contains("tangent junction"), "{e}");
    let hint = e.hint.to_lowercase();
    assert!(
        !hint.contains("0.001 does not"),
        "does not say that a 0.001 nudge fails: {e}"
    );
    let d = named_narrowing(&e.hint).unwrap_or_else(|| panic!("names `r - <d>`: {e}"));
    assert!(d > 0.0 && d <= 0.01, "narrowing {d} is at most 0.01: {e}");
}

#[test]
fn the_named_narrowing_rounds_like_the_oracle() {
    let e = err(&reproducer());
    let d = named_narrowing(&e.hint).unwrap_or_else(|| panic!("names `r - <d>`: {e}"));
    let src = narrowed(&format!("{d}"));
    let m = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
    assert_eq!(OcctKernel.solids(m.result()).unwrap().len(), 1);
    let v = OcctKernel.volume(m.result()).unwrap();
    let body = eval(&OcctKernel, BODY).unwrap_or_else(|e| panic!("{e}"));
    let vb = OcctKernel.volume(body.result()).unwrap();
    let expected = vb + CORNER_MATERIAL;
    assert!(
        (v - expected).abs() < 1e-4 * vb,
        "volume {v} vs V(body) {vb} + corner rounds {CORNER_MATERIAL} = {expected}"
    );

    // The STEP round-trip of `cad export`.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("hull_junction_nudge");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("narrowed.cad");
    std::fs::write(&file, &src).unwrap();
    let step = dir.join("narrowed.step");
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(["export", file.to_str().unwrap(), step.to_str().unwrap()])
        .output()
        .expect("run cad");
    assert!(
        o.status.success(),
        "cad export: {}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
}

/// T077 reproducer A: the selected plate top lines end at the junction, where a 0.001 or a
/// 0.05 inset fails (T077 research). A itself is rounded now (the junction fallback of
/// T196), so this check takes the A variant of `tangent_junction.rs` that still fails: a
/// spline end at x = 0, which the fallback does not round. Its error keeps the 1% (at least
/// 0.1) narrowing.
#[test]
fn a_selected_junction_edge_keeps_the_one_percent_rule() {
    let e = err(
        "plate = extrude(polyline([[0, -12.5], [100, -12.5], [100, 12.5], [10, 12.5], spline([[3, 0], [0, -12.5]])]), 6)\n\
         boss = cylinder(12.5, 20).move(100, 0, 0)\n\
         body = plate + boss\n\
         f = body.fillet(body.edges(created_by=plate, min_z=5.9, max_z=6.1) - body.edges(type=\"circle\"), 2)\n",
    );
    assert!(e.message.contains("tangent junction"), "{e}");
    assert!(e.hint.contains("1%"), "names the 1% narrowing: {e}");
    assert!(e.hint.contains("0.1"), "names at least 0.1: {e}");
    assert!(
        named_narrowing(&e.hint).is_none_or(|d| d >= 0.1),
        "no small narrowing for a selected junction edge: {e}"
    );
}

/// R with other bosses (r 12 at the origin, r 16 at (60, 0)): the rule follows the part, not
/// this reproducer. The nominal corner rounds fail at the junction; with the hull circles of
/// `plan` 0.001 smaller, the part is valid (no volume asserted here).
#[test]
fn other_bosses_get_the_same_small_narrowing() {
    let src = reproducer()
        .replace("circle(10)", "circle(12)")
        .replace("circle(20, at=[70, 0])", "circle(16, at=[60, 0])");
    let e = err(&src);
    assert!(e.message.contains("tangent junction"), "{e}");
    assert!(!e.hint.contains("0.001 does not"), "{e}");
    let d = named_narrowing(&e.hint).unwrap_or_else(|| panic!("names `r - <d>`: {e}"));
    assert!(d > 0.0 && d <= 0.01, "narrowing {d} is at most 0.01: {e}");
    let src = src
        .replace(
            "plan = hull([b0, b1], radius=80)",
            &format!("plan = hull([circle(12 - {d}), circle(16 - {d}, at=[60, 0])], radius=80)"),
        )
        .replace(
            "offset2d(plan, -3)",
            "offset2d(hull([b0, b1], radius=80), -3)",
        );
    let m = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
    assert_eq!(OcctKernel.solids(m.result()).unwrap().len(), 1);
}
