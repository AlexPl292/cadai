//! T019 acceptance checks (language part): `shell` and `hole` (plain, counterbore,
//! countersink).
//!
//! Provenance of expected values: analytic.
//! - Shell of `box(40, 30, 20)`, t = 2, top open: 24000 − 36·26·18 = 7152; top and bottom
//!   open: 24000 − 36·26·20 = 5280.
//! - Plate `box(60, 40, 10)`, V = 24000. Holes on the top face (z = 10) go down −Z:
//!   - plain ⌀8 through: removes π·4²·10 = 160π; blind 6 deep: π·16·6 = 96π;
//!   - counterbore ⌀6 through, ⌀11 × 4: π·(5.5²·4 + 3²·6) = 175π;
//!   - countersink ⌀6 through, ⌀12, 90°: cone height (6 − 3)/tan 45° = 3, frustum
//!     π·3/3·(6² + 6·3 + 3²) = 63π, rest π·9·7 = 63π, total 126π;
//!   - countersink ⌀6 through, ⌀12, default 82°: h = 3/tan 41°, frustum π·h/3·63,
//!     rest 9π·(10 − h).
//! - Side face y = 0 (normal −Y): ⌀4 blind 10 deep goes +Y: removes π·2²·10 = 40π.

use std::f64::consts::PI;

use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn metrics(src: &str) -> Metrics {
    OcctKernel.metrics(ok(src).result()).unwrap()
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

fn assert_bbox(m: &Metrics, min: [f64; 3], max: [f64; 3]) {
    for i in 0..3 {
        assert!(
            (m.bbox.min[i] - min[i]).abs() < 1e-5 && (m.bbox.max[i] - max[i]).abs() < 1e-5,
            "bbox {:?}..{:?}, expected {min:?}..{max:?}",
            m.bbox.min,
            m.bbox.max
        );
    }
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

fn assert_mentions(e: &LangError, words: &[&str]) {
    let text = e.to_string().to_lowercase();
    assert!(
        words.iter().any(|w| text.contains(&w.to_lowercase())),
        "error {text:?} mentions none of {words:?}"
    );
}

// ---- shell ------------------------------------------------------------------------------

const CUP: &str = "cup = box(40, 30, 20)\n";

#[test]
fn shell_with_open_top() {
    for line in [
        "result = cup.shell(cup.faces(\">Z\"), 2)",
        "result = shell(cup, cup.faces(\">Z\"), 2)",
        "result = cup.faces(\">Z\").shell(2)",
        "result = shell(cup.faces(\">Z\"), 2)",
        "result = cup.shell(faces=cup.faces(\">Z\"), thickness=2)",
        "result = hollow(cup, cup.faces(\">Z\"), 2)",
    ] {
        let m = metrics(&format!("{CUP}{line}\n"));
        assert!(m.valid, "{line}");
        assert_eq!(m.solids, 1, "{line}");
        assert_close(m.volume, 7152.0);
        assert_bbox(&m, [0.0, 0.0, 0.0], [40.0, 30.0, 20.0]);
    }
}

#[test]
fn shell_with_two_open_faces() {
    let m = metrics(&format!("{CUP}result = cup.shell(cup.faces(\"|Z\"), 2)\n"));
    assert_close(m.volume, 5280.0);
}

#[test]
fn shell_inner_walls_carry_the_statement_name() {
    let m = ok(&format!(
        "{CUP}s = cup.shell(cup.faces(\">Z\"), 2)\ninner = s.faces(created_by=s)\n"
    ));
    let inner = m.selection("inner").expect("selection `inner`");
    assert_eq!(inner.items.len(), 5);
}

#[test]
fn shell_failure_names_the_feature_and_the_faces_and_keeps_nothing() {
    let e = err(&format!(
        "{CUP}walls = cup.shell(cup.faces(\">Z\"), 16)\nresult = walls\n"
    ));
    assert_eq!(e.line, 2, "{e}");
    // The feature, the statement and the selected face (area 40·30 = 1200 at the top centre).
    assert_mentions_all(
        &e,
        &["shell", "walls", "1 face", "area 1200", "(20, 15, 20)"],
    );
}

#[test]
fn shell_rejects_edges_and_bad_thickness() {
    let e = err(&format!("{CUP}result = cup.shell(cup.edges(\">Z\"), 2)\n"));
    assert_mentions(&e, &["faces"]);
    let e = err(&format!("{CUP}result = cup.shell(cup.faces(\">Z\"), 0)\n"));
    assert_mentions(&e, &["thickness = 0.0 is not valid"]);
}

#[test]
fn shell_with_a_negative_thickness_is_the_inward_wall() {
    let m = metrics(&format!("{CUP}result = cup.shell(cup.faces(\">Z\"), -2)\n"));
    assert_close(m.volume, 7152.0);
}

#[test]
fn shell_rejects_faces_of_another_shape() {
    let e = err(&format!(
        "{CUP}other = box(40, 30, 20)\nresult = cup.shell(other.faces(\">Z\"), 2)\n"
    ));
    assert_mentions(&e, &["another shape"]);
}

// ---- hole -------------------------------------------------------------------------------

const PLATE: &str = "plate = box(60, 40, 10)\ntop = plate.face(\">Z\")\n";

fn plate_hole(args: &str) -> Metrics {
    metrics(&format!("{PLATE}result = plate.hole(top, {args})\n"))
}

#[test]
fn plain_through_hole() {
    for src in [
        format!("{PLATE}result = plate.hole(top, at=[15, 20, 10], diameter=8, through=true)\n"),
        format!("{PLATE}result = hole(plate, top, [15, 20, 10], 8, through=true)\n"),
        format!("{PLATE}result = top.hole(at=[15, 20, 10], diameter=8, through=true)\n"),
        format!("{PLATE}result = plate.hole(top, at=[15, 20, 10], d=8, through_all=true)\n"),
    ] {
        let m = metrics(&src);
        assert!(m.valid, "{src}");
        assert_close(m.volume, 24000.0 - 160.0 * PI);
        assert_bbox(&m, [0.0, 0.0, 0.0], [60.0, 40.0, 10.0]);
    }
}

#[test]
fn blind_hole_has_a_flat_bottom_at_the_depth() {
    let m = plate_hole("at=[15, 20, 10], diameter=8, depth=6");
    assert_close(m.volume, 24000.0 - 96.0 * PI);
    // A flat bottom: 6 planes + 1 cylinder + 1 bottom disc.
    assert_eq!(m.face_types.plane, 7);
    assert_eq!(m.face_types.cylinder, 1);
    assert_eq!(m.face_types.cone, 0);
}

#[test]
fn counterbore_hole() {
    let m =
        plate_hole("at=[15, 20, 10], diameter=6, through=true, cbore_diameter=11, cbore_depth=4");
    assert_close(m.volume, 24000.0 - 175.0 * PI);
    assert_eq!(m.face_types.cylinder, 2);
}

#[test]
fn countersink_hole() {
    let m = plate_hole("at=[15, 20, 10], diameter=6, through=true, csk_diameter=12, csk_angle=90");
    assert_close(m.volume, 24000.0 - 126.0 * PI);
    assert_eq!(m.face_types.cone, 1);
    assert_eq!(m.face_types.cylinder, 1);
}

#[test]
fn countersink_angle_defaults_to_82_degrees() {
    let h = 3.0 / 41f64.to_radians().tan();
    let removed = PI * h / 3.0 * 63.0 + 9.0 * PI * (10.0 - h);
    let m = plate_hole("at=[15, 20, 10], diameter=6, through=true, csk_diameter=12");
    assert_close(m.volume, 24000.0 - removed);
}

#[test]
fn hole_in_a_side_face_goes_against_its_normal() {
    let m = metrics(&format!(
        "{PLATE}front = plate.face(\"<Y\")\nresult = plate.hole(front, at=[30, 0, 5], diameter=4, depth=10)\n"
    ));
    assert_close(m.volume, 24000.0 - 40.0 * PI);
    assert_bbox(&m, [0.0, 0.0, 0.0], [60.0, 40.0, 10.0]);
}

#[test]
fn several_points_give_several_holes() {
    let m = plate_hole("at=[[15, 20, 10], [45, 20, 10]], diameter=8, through=true");
    assert_close(m.volume, 24000.0 - 320.0 * PI);
    assert_eq!(m.face_types.cylinder, 2);
}

#[test]
fn hole_faces_carry_the_statement_name() {
    let m = ok(&format!(
        "{PLATE}h = plate.hole(top, at=[15, 20, 10], diameter=6, through=true, cbore_diameter=11, cbore_depth=4)\nbores = h.faces(type=\"cylinder\", created_by=h)\n"
    ));
    let bores = m.selection("bores").expect("selection `bores`");
    assert_eq!(bores.items.len(), 2);
}

#[test]
fn hole_needs_exactly_one_planar_face() {
    let e = err(&format!(
        "{PLATE}result = plate.hole(plate.faces(\"|Z\"), at=[15, 20, 10], diameter=8, through=true)\n"
    ));
    assert_mentions_all(&e, &["one", "2 faces"]);
    let e = err(
        "c = cylinder(10, 20)\nresult = c.hole(c.face(type=\"cylinder\"), at=[10, 0, 10], diameter=2, depth=3)\n",
    );
    assert_mentions(&e, &["planar"]);
    let e = err(&format!(
        "{PLATE}result = plate.hole(plate.edges(\">Z\"), at=[15, 20, 10], diameter=8, through=true)\n"
    ));
    assert_mentions(&e, &["face"]);
}

#[test]
fn hole_point_must_lie_on_the_face_plane() {
    let e = err(&format!(
        "{PLATE}result = plate.hole(top, at=[15, 20, 8], diameter=8, through=true)\n"
    ));
    assert_mentions_all(&e, &["plane", "2"]);
    let e = err(&format!(
        "{PLATE}result = plate.hole(top, at=[15, 20], diameter=8, through=true)\n"
    ));
    assert_mentions(&e, &["3 numbers", "[x, y, z]"]);
}

#[test]
fn hole_depth_or_through() {
    let e = err(&format!(
        "{PLATE}result = plate.hole(top, at=[15, 20, 10], diameter=8)\n"
    ));
    assert_mentions_all(&e, &["depth", "through"]);
    let e = err(&format!(
        "{PLATE}result = plate.hole(top, at=[15, 20, 10], diameter=8, depth=5, through=true)\n"
    ));
    assert_mentions_all(&e, &["depth", "through"]);
    let e = err(&format!(
        "{PLATE}result = plate.hole(top, at=[15, 20, 10], diameter=8, depth=0)\n"
    ));
    assert_mentions(&e, &["depth"]);
    let e = err(&format!(
        "{PLATE}result = plate.hole(top, at=[15, 20, 10], diameter=0, through=true)\n"
    ));
    assert_mentions(&e, &["diameter"]);
}

#[test]
fn counterbore_and_countersink_arguments_are_checked() {
    for (args, words) in [
        // Counterbore not wider than the hole.
        (
            "diameter=6, through=true, cbore_diameter=6, cbore_depth=4",
            &["cbore_diameter"][..],
        ),
        // Counterbore needs both values.
        (
            "diameter=6, through=true, cbore_diameter=11",
            &["cbore_depth"][..],
        ),
        (
            "diameter=6, through=true, cbore_depth=4",
            &["cbore_diameter"][..],
        ),
        // Counterbore as deep as the hole.
        (
            "diameter=6, depth=4, cbore_diameter=11, cbore_depth=4",
            &["cbore_depth"][..],
        ),
        // Both kinds at once.
        (
            "diameter=6, through=true, cbore_diameter=11, cbore_depth=4, csk_diameter=12",
            &["cbore", "csk"][..],
        ),
        // Countersink not wider than the hole.
        (
            "diameter=6, through=true, csk_diameter=5",
            &["csk_diameter"][..],
        ),
        // Countersink angle out of range.
        (
            "diameter=6, through=true, csk_diameter=12, csk_angle=180",
            &["csk_angle"][..],
        ),
        // Countersink cone deeper than a blind hole: h = 3 at 90°.
        (
            "diameter=6, depth=2, csk_diameter=12, csk_angle=90",
            &["csk", "depth"][..],
        ),
    ] {
        let e = err(&format!(
            "{PLATE}result = plate.hole(top, at=[15, 20, 10], {args})\n"
        ));
        assert_mentions_all(&e, words);
    }
}

#[test]
fn hole_that_misses_the_part_is_an_error() {
    let e = err(&format!(
        "{PLATE}result = plate.hole(top, at=[100, 20, 10], diameter=8, through=true)\n"
    ));
    assert_mentions(&e, &["removes nothing"]);
}

#[test]
fn hole_face_of_another_shape_is_an_error() {
    let e = err(&format!(
        "{PLATE}other = box(60, 40, 10)\nresult = plate.hole(other.face(\">Z\"), at=[15, 20, 10], diameter=8, through=true)\n"
    ));
    assert_mentions(&e, &["another shape"]);
}

/// Review: with several points, a hole that removes nothing is reported at its own point.
#[test]
fn hole_that_removes_nothing_names_its_point() {
    let line =
        "result = plate.hole(top, at=[[15, 20, 10], [15, 20, 10]], diameter=8, through=true)";
    let e = err(&format!("{PLATE}{line}\n"));
    // Column of the second point in the line (1-based).
    let col = line.rfind("[15, 20, 10]").unwrap() + 1;
    assert_eq!((e.line, e.col), (3, col), "{e}");
    assert_mentions(&e, &["[15, 20, 10]"]);
}
