//! T068 acceptance checks (language part): `full_round` replaces a face between two parallel
//! side faces with a half round tangent to both sides.
//!
//! Provenance of expected values:
//! - Box 40 × 4 × 10, full round on the top: the section becomes a 4 × 8 rectangle plus a
//!   half disk of radius 2, so V = 40·(4·8 + π·2²/2) = 1280 + 80π (analytic); the top of the
//!   round is still at z = 10.
//! - Sloped rib on a plate: oracle `evals/parts/full_round_rib/oracle.py` (build123d, rib ∩
//!   (region below the axis plane ∪ cylinder) fused to the plate), measured with
//!   `oracle/measure.py`: V = 5139.761118491946. Analytic cross-check in that file:
//!   4000 + 1200 − 60.23888122 = 5139.76111878.

use std::f64::consts::PI;

use cad_kernel::{GeomKind, Kernel, OcctKernel, OcctShape, SubShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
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

fn assert_close(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "got {got}, expected {want}"
    );
}

/// Volume of a valid one-solid result.
fn volume(m: &Model<OcctShape>) -> f64 {
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    metrics.volume
}

fn assert_mentions_all(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    for w in words {
        assert!(
            text.contains(&w.to_lowercase()),
            "error {text:?} does not mention {w:?}"
        );
    }
}

const BOX: &str = "b = box(40, 4, 10)\n";

const RIB: &str = "plate = translate(box(40, 20, 5), 0, -12, -5)\n\
                   rib = extrude(polygon([[5, 0], [35, 0], [5, 20]], plane=XZ), 4)\n\
                   part = plate + rib\n";

/// Oracle volume of the sloped rib with a full round (see the module comment).
const RIB_VOLUME: f64 = 5139.761118491946;

fn box_top_round_checks(src: &str) {
    let m = ok(src);
    let k = OcctKernel;
    let metrics = k.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    assert_close(metrics.volume, 1280.0 + 80.0 * PI);
    assert_close(metrics.bbox.max[2], 10.0);
    let faces = k.faces(m.result()).unwrap();
    let cylinders: Vec<&SubShape> = faces
        .iter()
        .filter(|f| f.kind == GeomKind::Cylinder)
        .collect();
    assert_eq!(cylinders.len(), 1, "faces: {faces:?}");
    assert_close(cylinders[0].radius.unwrap(), 2.0);
    let tagged: Vec<&SubShape> = faces
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "result"))
        .collect();
    assert!(!tagged.is_empty(), "no face carries the tag `result`");
    assert!(
        tagged.iter().all(|f| f.kind == GeomKind::Cylinder),
        "faces tagged `result` that are not the round: {tagged:?}"
    );
}

#[test]
fn box_top_becomes_a_half_round() {
    box_top_round_checks(&format!("{BOX}result = b.face(\">Z\").full_round()\n"));
}

#[test]
fn function_form_and_alias() {
    box_top_round_checks(&format!("{BOX}result = full_round(b, b.face(\">Z\"))\n"));
    box_top_round_checks(&format!(
        "{BOX}result = full_round_fillet(b, face=b.face(\">Z\"))\n"
    ));
}

#[test]
fn sloped_rib_on_a_plate_matches_the_oracle() {
    let m = ok(&format!(
        "{RIB}result = part.faces(\"#Y\", created_by=rib, min_x=10).full_round()\n"
    ));
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    assert_close(metrics.volume, RIB_VOLUME);
}

#[test]
fn cylinder_top_is_an_error_that_names_the_face() {
    let e = err("c = cylinder(5, 10)\nresult = c.face(\">Z\").full_round()\n");
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["full_round", "plane", "(0, 0, 10)", "parallel"]);
}

#[test]
fn tapered_face_is_an_error_that_names_the_face() {
    // Trapezoid section: the side faces lean in, so they are not parallel.
    let e = err(
        "p = extrude(polygon([[0, 0], [10, 0], [7, 8], [3, 8]], plane=XZ), 40)\n\
         result = p.face(\">Z\").full_round()\n",
    );
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["full_round", "(5, -20, 8)", "parallel"]);
}

#[test]
fn edges_are_an_error() {
    let e = err(&format!("{BOX}result = full_round(b, b.edges(\">Z\"))\n"));
    assert_mentions_all(&e, &["face"]);
}

// ---- review checks ------------------------------------------------------------------------

#[test]
fn face_wider_than_the_side_distance_is_an_error() {
    // The rib top and the block top merge into one T-shaped face that reaches past the rib
    // sides (y −8..12, sides 4 apart). A round across it is no rib round.
    let e = err("r = box(40, 4, 10)\n\
         blk = translate(box(20, 20, 10), 30, -8, 0)\n\
         p = r + blk\n\
         result = p.face(\">Z\").full_round()\n");
    assert_eq!(e.line, 4, "{e}");
    assert_mentions_all(&e, &["full_round", "plane"]);
}

#[test]
fn wall_lower_than_the_radius_is_an_error() {
    // Width 4 → radius 2, but the sides are only 1 high.
    let e = err("b = box(40, 4, 1)\nresult = b.face(\">Z\").full_round()\n");
    assert_eq!(e.line, 2, "{e}");
    assert_mentions_all(&e, &["full_round", "(20, 2, 1)"]);
}

#[test]
fn slot_end_in_plan_becomes_a_half_round() {
    // T091: the end at x = 15 of a 4 wide through slot (z 0..10) gets a half round of
    // radius 2: added 10·(4·2 − π·2²/2), so V = 8000 − 400 + 80 − 20π (analytic).
    let m = ok(
        "b = box(40, 20, 10) - translate(box(10, 4, 20), 15, 8, -5)\n\
         result = b.faces(\"+X\", max_x=20).full_round()\n",
    );
    assert_close(volume(&m), 7680.0 - 20.0 * PI);
}

#[test]
fn fillet_of_slot_end_edges_points_to_full_round() {
    // T091: the two edges are 2r apart and bound a slot end, which `full_round` rounds.
    let e = err(
        "b = box(40, 20, 10) - translate(box(10, 4, 20), 15, 8, -5)\n\
         result = b.edges(\"|Z\", min_x=14, max_x=16, min_y=7, max_y=13).fillet(2)\n",
    );
    assert_mentions_all(&e, &["full_round"]);
}

/// T308: a fillet of both sides of a strip 2r wide between parallel side planes is made as
/// the full round of the strip (the same volume as `full_round` on it).
#[test]
fn fillet_of_both_sides_of_a_strip_is_the_full_round() {
    for (src, want) in [
        (
            format!("{BOX}result = b.edges(\"|X\", min_z=9).fillet(2)\n"),
            1280.0 + 80.0 * PI,
        ),
        (
            format!(
                "{RIB}result = part.edges(created_by=rib, min_x=6, min_z=0.5, max_z=19.5).fillet(2)\n"
            ),
            RIB_VOLUME,
        ),
    ] {
        let m = ok(&src);
        assert_close(volume(&m), want);
        assert!(
            m.notes.iter().any(|n| n.contains("full round")),
            "notes: {:?}",
            m.notes
        );
    }
}

// ---- T080: drafted rib ----------------------------------------------------------------------

/// Rib section on YZ (local x = +Y, local y = +Z), extruded 30 along +X: top y 8..12 at
/// z = 15, bottom at z = 5. `left`/`right` are the bottom y of the sides; a side drafted by α
/// about the top plane is 10·tan α wider at the bottom (10·tan 5° = 0.8748866352592399,
/// 10·tan 3° = 0.5240777928304120).
fn drafted_rib(left: &str, right: &str) -> String {
    format!(
        "plate = box(40, 20, 5)\n\
         rib = translate(extrude(polygon([[{left}, 5], [{right}, 5], [12, 15], [8, 15]], \
         plane=YZ), 30), 5, 0, 0)\n\
         part = plate + rib\n\
         result = part.face(\">Z\").full_round()\n"
    )
}

/// Analytic (T080 task file): R = (w/2)·cos α / (1 − sin α) for the circle tangent to the top
/// line at its middle and to both side lines, w = 4, α = 5°.
const DRAFTED_RADIUS: f64 = 2.182617002138543;

/// Analytic (T080 task file): plate 4000 + rib trapezoid 30·(4 + 4 + 20·tan 5°)/2·10 minus
/// 2·30 corner areas; corner = kite (centre, top middle, top corner, tangent point) − sector
/// (90° − α)·R²/2 = 0.8316016270 (a strip integration gives the same to 1e-11).
const DRAFTED_VOLUME: f64 = 5412.569892954916;

#[test]
fn drafted_rib_gets_a_round_tangent_to_both_drafted_sides() {
    let m = ok(&drafted_rib("7.12511336474076", "12.87488663525924"));
    let k = OcctKernel;
    let metrics = k.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    assert!(
        (metrics.volume - DRAFTED_VOLUME).abs() <= 0.01,
        "volume {} expected {DRAFTED_VOLUME}",
        metrics.volume
    );
    let faces = k.faces(m.result()).unwrap();
    let rounds: Vec<&SubShape> = faces
        .iter()
        .filter(|f| f.kind == GeomKind::Cylinder && f.tags.iter().any(|t| t == "result"))
        .collect();
    assert_eq!(rounds.len(), 1, "faces: {faces:?}");
    let r = rounds[0].radius.unwrap();
    assert!(
        (r - DRAFTED_RADIUS).abs() <= 1e-5,
        "radius {r} expected {DRAFTED_RADIUS}"
    );
}

#[test]
fn sides_drafted_by_different_angles_are_an_error_that_names_the_angles() {
    // One side vertical (0°), the other drafted 5°.
    let e = err(&drafted_rib("8", "12.87488663525924"));
    assert_eq!(e.line, 4, "{e}");
    assert_mentions_all(&e, &["full_round", "(20, 10, 15)", "0°", "5°"]);
    // 3° and 5°.
    let e = err(&drafted_rib("7.475922207169588", "12.87488663525924"));
    assert_eq!(e.line, 4, "{e}");
    assert_mentions_all(&e, &["full_round", "(20, 10, 15)", "3°", "5°"]);
}

// ---- T080 review checks -------------------------------------------------------------------

#[test]
fn leaning_rib_is_an_error_that_says_it_leans() {
    // Parallel sides tilted 5° to +Y: bottom y 8..12 at z = 5, top y 8.8749..12.8749 at
    // z = 15 (10·tan 5° = 0.8748866352592399). The sides are not symmetric about the top.
    let e = err("plate = box(40, 20, 5)\n\
         rib = translate(extrude(polygon([[8, 5], [12, 5], [12.87488663525924, 15], \
         [8.87488663525924, 15]], plane=YZ), 30), 5, 0, 0)\n\
         part = plate + rib\n\
         result = part.face(\">Z\").full_round()\n");
    assert_eq!(e.line, 4, "{e}");
    assert_mentions_all(&e, &["full_round", "leans", "5°"]);
}

#[test]
fn steep_sides_are_an_error_that_names_the_angle() {
    // Both sides drafted 20° (10·tan 20° = 3.639702342662023), past the 10° limit.
    let e = err(&drafted_rib("4.360297657337977", "15.639702342662023"));
    assert_eq!(e.line, 4, "{e}");
    assert_mentions_all(&e, &["full_round", "(20, 10, 15)", "20°", "10°"]);
}

// ---- T091: slot or window end (concave) -----------------------------------------------------

/// Block 40 × 20 × 10 with a through slot along Y: x 10..30, z 3..7 (w = 4, r = 2).
const SLOT: &str = "b = box(40, 20, 10) - box(20, 20, 4).move(10, 0, 3)\n";

/// Analytic: the round adds the 4 × 2 rectangle minus the half disk of radius 2 per unit of
/// the 20 long end: 20·(4·2 − π·2²/2) = 160 − 40π.
const SLOT_END_FILL: f64 = 160.0 - 40.0 * PI;

fn assert_tight(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs(),
        "got {got}, expected {want}"
    );
}

#[test]
fn slot_end_becomes_a_half_round() {
    let m = ok(&format!(
        "{SLOT}result = b.face(\"+X\", max_x=11).full_round()\n"
    ));
    let k = OcctKernel;
    let metrics = k.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    assert_tight(metrics.volume, 6400.0 + SLOT_END_FILL);
    for (got, want) in metrics
        .bbox
        .min
        .iter()
        .chain(metrics.bbox.max.iter())
        .zip([0.0, 0.0, 0.0, 40.0, 20.0, 10.0])
    {
        assert!((got - want).abs() <= 1e-6, "bbox {:?}", metrics.bbox);
    }
    let faces = k.faces(m.result()).unwrap();
    let rounds: Vec<&SubShape> = faces
        .iter()
        .filter(|f| f.kind == GeomKind::Cylinder)
        .collect();
    assert_eq!(rounds.len(), 1, "faces: {faces:?}");
    assert_close(rounds[0].radius.unwrap(), 2.0);
    assert!(
        rounds[0].tags.iter().any(|t| t == "result"),
        "the round does not carry the tag `result`: {:?}",
        rounds[0]
    );
}

#[test]
fn both_slot_ends_become_half_rounds() {
    let m = ok(&format!(
        "{SLOT}r1 = b.face(\"+X\", max_x=11).full_round()\n\
         result = r1.face(\"-X\", min_x=29, max_x=31).full_round()\n"
    ));
    assert_tight(volume(&m), 6400.0 + 2.0 * SLOT_END_FILL);
}

#[test]
fn tapered_pocket_end_is_an_error_that_names_the_face() {
    // Pocket walls at ±16.7° to X (atan(6/20)): not parallel, past any draft limit.
    let e = err("b = box(40, 20, 10)\n\
         p = b.pocket(polygon([[10, 2], [30, 8], [30, 12], [10, 18]]).move(0, 0, 10), 5)\n\
         result = p.face(\"-X\", min_x=29, max_x=31).full_round()\n");
    assert_eq!(e.line, 3, "{e}");
    assert_mentions_all(&e, &["full_round", "(30, 10, 7.5)", "parallel"]);
}

// ---- T091 review checks -------------------------------------------------------------------

#[test]
fn steep_tapered_pocket_end_error_speaks_of_a_slot_end() {
    // The walls face each other: the message and the hint must name a slot or pocket end,
    // not a rib or wedge.
    let e = err("b = box(40, 20, 10)\n\
         p = b.pocket(polygon([[10, 2], [30, 8], [30, 12], [10, 18]]).move(0, 0, 10), 5)\n\
         result = p.face(\"-X\", min_x=29, max_x=31).full_round()\n");
    assert!(e.message.contains("slot"), "message: {}", e.message);
    assert!(!e.message.contains("wedge"), "message: {}", e.message);
    assert!(e.hint.contains("slot"), "hint: {}", e.hint);
}

// ---- T092: cylindrical end faces --------------------------------------------------------------

/// Ring R30/R25, z = 0..20, with a window z = 5..15 over −45°..45° through the wall.
const RING_WINDOW: &str = "ring = cylinder(30, 20) - cylinder(25, 20)\n\
                           win = revolve(rect(7, 10, plane=XZ).move(24, 0, 5), 90).rotate(-45)\n\
                           w = ring - win\n";

/// V(w) = 5500π − 687.5π = 4812.5π (ring minus a 90° sector of the annulus, 10 high), plus
/// the fill ∫₀⁵ (10 − 2·√(25 − (5 − u)²)) · (√(900 − u²) − √(625 − u²)) du
/// = 53.7270428426264 (scipy `quad`, estimated error 1.2e-13; u = distance from the end
/// plane). Oracle `tests/oracle/full_round_window.py` with `oracle/measure.py`:
/// 15172.641686457506 (1.2e-10 relative).
const RING_WINDOW_ROUNDED: f64 = 4812.5 * PI + 53.7270428426264;

#[test]
fn window_end_through_a_tube_wall_becomes_a_half_round() {
    let m = ok(&format!(
        "{RING_WINDOW}result = w.face(created_by=win, max_y=-10).full_round()\n"
    ));
    let k = OcctKernel;
    let metrics = k.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    assert_close(metrics.volume, RING_WINDOW_ROUNDED);
    let faces = k.faces(m.result()).unwrap();
    let rounds: Vec<&SubShape> = faces
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "result"))
        .collect();
    assert_eq!(rounds.len(), 1, "faces: {faces:?}");
    assert_eq!(rounds[0].kind, GeomKind::Cylinder);
    assert_close(rounds[0].radius.unwrap(), 5.0);
}

/// Plate, round boss R10 at the origin, rib 6 wide from inside the boss to x = 35.
const BOSS_RIB: &str = "plate = box(60, 40, 5).move(-20, -20, -5)\n\
                        boss = cylinder(10, 20)\n\
                        rib = box(30, 6, 10).move(5, -3, 0)\n\
                        part = plate + boss + rib\n";

/// Oracle `tests/oracle/full_round_boss.py` (build123d, `oracle/measure.py`). Analytic
/// cross-check: 12000 + 2000π + ∫₋₃³ (7 + √(9 − y²))(35 − √(100 − y²)) dy
/// = 19694.611238258592 (8e-12 relative).
const BOSS_RIB_ROUNDED: f64 = 19694.61123842152;

#[test]
fn rib_ending_at_a_round_boss_gets_a_full_round() {
    let m = ok(&format!(
        "{BOSS_RIB}result = part.face(\">Z\", created_by=rib).full_round()\n"
    ));
    assert_close(volume(&m), BOSS_RIB_ROUNDED);
}

#[test]
fn conical_end_neighbour_is_an_error_that_names_the_face_and_type() {
    let e = err("plate = box(60, 40, 5).move(-20, -20, -5)\n\
         boss = cone(12, 8, 20)\n\
         rib = box(30, 6, 10).move(5, -3, 0)\n\
         part = plate + boss + rib\n\
         result = part.face(\">Z\", created_by=rib).full_round()\n");
    assert_eq!(e.line, 5, "{e}");
    // The face is the cone of the boss; the text says which end faces work.
    assert_mentions_all(
        &e,
        &["full_round", "cone", "(-0.5519, 0, 9.5534)", "cylindrical"],
    );
}

// ---- T092 review checks -------------------------------------------------------------------

/// Plate and a rib 6 wide, 10 high, x = 5..35 (no boss).
const PLAIN_RIB: &str = "plate = box(60, 40, 5).move(-20, -20, -5)\n\
                         rib = box(30, 6, 10).move(5, -3, 0)\n\
                         part = plate + rib\n";

#[test]
fn hole_through_the_rib_top_is_still_an_error() {
    // The hole wall is not an end of the round. The base commit gave an error here; a
    // result would be the unrounded rib (the round is lost).
    let e = err(&format!(
        "{PLAIN_RIB}p2 = part - cylinder(1.5, 40).move(20, 0, -10)\n\
         result = p2.face(\">Z\", created_by=rib).full_round()\n"
    ));
    assert_eq!(e.line, 5, "{e}");
    assert_mentions_all(&e, &["full_round", "cylinder"]);
}

#[test]
fn fillet_at_the_rib_end_is_still_an_error() {
    // The fillet cylinder's axis runs through the round. The base commit gave an error
    // here; a result kept square corner stubs at the rib end.
    let e = err(&format!(
        "{PLAIN_RIB}p2 = part.edges(\"|Y\", min_x=34, min_z=9).fillet(1)\n\
         result = p2.face(\">Z\", created_by=rib).full_round()\n"
    ));
    assert_eq!(e.line, 5, "{e}");
    assert_mentions_all(&e, &["full_round", "cylinder"]);
}

#[test]
fn spline_end_neighbour_is_an_error_that_names_the_face_and_type() {
    // The boss outline has a spline side; its extruded face is the rib's end neighbour.
    let e = err("plate = box(60, 40, 5).move(-20, -20, -5)\n\
         boss = extrude(polyline([[0, -12], spline([[12, 0], [0, 12]]), [-8, 0], [0, -12]]), 20)\n\
         rib = box(30, 6, 10).move(5, -3, 0)\n\
         part = plate + boss + rib\n\
         result = part.face(\">Z\", created_by=rib).full_round()\n");
    assert_eq!(e.line, 5, "{e}");
    assert_mentions_all(&e, &["full_round", "(6.6308, 0, 10.482)", "surface type"]);
}

// ---- T238: several faces in one statement -----------------------------------------------------

/// Box 100 × 30 × 10 with two through windows 20 × 6 (x 26..46 and 54..74, 8 apart; y 12..18).
const WINDOWS: &str = "b = box(100, 30, 10)\n\
                       w = group([box(20, 6, 10).move(26, 12, 0), box(20, 6, 10).move(54, 12, 0)])\n\
                       p = b - w\n";

/// Analytic: each of the 4 window ends (6 wide, 10 high) gains the corners of a 6 × 3
/// rectangle outside an R3 half disk: (6·3 − π·3²/2)·10.
fn windows_rounded() -> f64 {
    30000.0 - 2.0 * 20.0 * 6.0 * 10.0 + 4.0 * (18.0 - 4.5 * PI) * 10.0
}

/// Plate 60 × 40 × 5 (z −5..0) with three separate ribs 4 wide, 8 high, 50, 30 and 40 long.
const RIBS: &str = "plate = box(60, 40, 5).move(0, 0, -5)\n\
                    p = plate + box(50, 4, 8).move(5, 5, 0) + box(30, 4, 8).move(5, 18, 0) \
                    + box(40, 4, 8).move(5, 31, 0)\n";

/// Analytic: plate 12000 + ribs 4·8·120; each rib loses (4·2 − π·2²/2)·L, ΣL = 120.
fn ribs_rounded() -> f64 {
    12000.0 + 4.0 * 8.0 * 120.0 - (8.0 - 2.0 * PI) * 120.0
}

fn assert_rel(got: f64, want: f64, rel: f64) {
    assert!(
        (got - want).abs() <= rel * want.abs(),
        "got {got}, expected {want} (relative {rel})"
    );
}

fn round_faces(m: &Model<OcctShape>, tag: &str) -> Vec<SubShape> {
    OcctKernel
        .faces(m.result())
        .unwrap()
        .into_iter()
        .filter(|f| f.tags.iter().any(|t| t == tag))
        .collect()
}

#[test]
fn four_window_ends_in_one_statement_become_r3_rounds() {
    let m = ok(&format!(
        "{WINDOWS}result = p.faces(\"|X\", created_by=w).full_round()\n"
    ));
    assert_close(volume(&m), windows_rounded());
    let rounds = round_faces(&m, "result");
    assert_eq!(rounds.len(), 4, "{rounds:?}");
    for f in &rounds {
        assert_eq!(f.kind, GeomKind::Cylinder);
        assert_close(f.radius.unwrap(), 3.0);
    }
}

#[test]
fn function_form_takes_several_faces() {
    let m = ok(&format!(
        "{WINDOWS}result = full_round(p, p.faces(\"|X\", created_by=w))\n"
    ));
    assert_close(volume(&m), windows_rounded());
}

#[test]
fn one_statement_equals_the_single_face_form_in_turn() {
    let multi = ok(&format!(
        "{WINDOWS}result = p.faces(\"|X\", created_by=w).full_round()\n"
    ));
    let single = ok(&format!(
        "{WINDOWS}r1 = p.face(\"|X\", type=\"plane\", min_x=25, max_x=27).full_round()\n\
         r2 = r1.face(\"|X\", type=\"plane\", min_x=45, max_x=47).full_round()\n\
         r3 = r2.face(\"|X\", type=\"plane\", min_x=53, max_x=55).full_round()\n\
         result = r3.face(\"|X\", type=\"plane\", min_x=73, max_x=75).full_round()\n"
    ));
    assert_rel(volume(&multi), volume(&single), 1e-9);
    let k = OcctKernel;
    assert_eq!(
        k.faces(multi.result()).unwrap().len(),
        k.faces(single.result()).unwrap().len()
    );
}

#[test]
fn three_rib_tops_in_one_statement_become_r2_rounds() {
    let m = ok(&format!("{RIBS}result = p.faces(\">Z\").full_round()\n"));
    assert_close(volume(&m), ribs_rounded());
    let rounds = round_faces(&m, "result");
    assert_eq!(rounds.len(), 3, "{rounds:?}");
    for f in &rounds {
        assert_eq!(f.kind, GeomKind::Cylinder);
        assert_close(f.radius.unwrap(), 2.0);
    }
    assert_close(OcctKernel.metrics(m.result()).unwrap().bbox.max[2], 8.0);
}

#[test]
fn a_face_that_cannot_be_rounded_is_named_with_the_single_face_reason() {
    // `+Z` holds the three rib tops and the plate top between them; the plate top is the
    // face the single-face form refuses.
    let multi = err(&format!("{RIBS}result = p.faces(\"+Z\").full_round()\n"));
    let single = err(&format!(
        "{RIBS}result = p.face(\"+Z\", max_z=1).full_round()\n"
    ));
    let reason = single
        .message
        .split(": ")
        .find(|s| s.contains("wide across its side faces"))
        .unwrap_or_else(|| panic!("no reason in the single-face error: {single}"))
        .split(". ")
        .next()
        .unwrap()
        .to_string();
    assert_mentions_all(
        &multi,
        &[
            "full_round",
            "plane (area 1920) at (31.0417, 20.2708, 0)",
            &reason,
        ],
    );
    assert!(
        !multi.message.contains("exactly one face"),
        "{}",
        multi.message
    );
    assert_eq!(multi.line, 3, "{multi}");
}

// ---- T238 review checks: one round shortens the sides of another ----------------------------

/// A window 5 long and 6 wide: after one end becomes an R3 round, the sides reach only 2 in
/// front of the other end. The single-face form in turn refuses the second end; the
/// one-statement form gives no solid either (base 1baf525: an error too).
#[test]
fn short_window_ends_in_one_statement_are_an_error_as_in_turn() {
    const SHORT: &str = "b = box(40, 30, 10)\n\
                         w = box(5, 6, 10).move(10, 12, 0)\n\
                         p = b - w\n";
    err(&format!(
        "{SHORT}r1 = p.face(\"|X\", type=\"plane\", min_x=9, max_x=11).full_round()\n\
         result = r1.face(\"|X\", type=\"plane\", min_x=14, max_x=16).full_round()\n"
    ));
    let e = err(&format!(
        "{SHORT}result = p.faces(\"|X\", created_by=w).full_round()\n"
    ));
    assert_eq!(e.line, 4, "{e}");
    assert_mentions_all(&e, &["full_round"]);
}

/// A rib 3 long, 4 wide, 8 high: after one end becomes an R2 round, the other end's sides
/// reach only 1 below it. As above, both forms are errors (base 1baf525: an error too).
#[test]
fn short_rib_ends_in_one_statement_are_an_error_as_in_turn() {
    const SHORT: &str = "plate = box(60, 40, 5).move(0, 0, -5)\n\
                         p = plate + box(3, 4, 8).move(5, 5, 0)\n";
    err(&format!(
        "{SHORT}r1 = p.face(\"|X\", min_z=1, max_y=10, max_x=6).full_round()\n\
         result = r1.face(\"|X\", type=\"plane\", min_z=1, max_y=10, min_x=7).full_round()\n"
    ));
    let e = err(&format!(
        "{SHORT}result = p.faces(\"|X\", min_z=1, max_y=10).full_round()\n"
    ));
    assert_eq!(e.line, 3, "{e}");
    assert_mentions_all(&e, &["full_round"]);
}
