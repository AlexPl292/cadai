//! T301 acceptance checks: a bounding-box query (`part.bbox()`, `bbox(part)`, also
//! `bounding_box` and `bounds`) gets an error that names where the bbox is printed and the
//! extrude direction of `XZ`, not the hint `box`; the modeling card states that direction.
//!
//! Provenance of expected values:
//! - error positions: the parser convention (a method call is at its method name, a function
//!   call at its name), columns counted with `awk '{print index($0, "bbox")}'`.
//! - extrude direction: analytic. XZ has the normal −Y (build123d `Plane.XZ.z_dir =
//!   (0, -1, 0)`), so the 40 × 5 rectangle on XZ extruded by 20 spans y −20..0, and with
//!   `symmetric=true` (the total distance, half on each side) y −10..10. x 0..40, z 0..5 are
//!   the profile's local x = X and local y = Z.

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const PROFILE: &str = "prof = polygon([[0, 0], [40, 0], [40, 5], [0, 5]], plane=XZ)\n";

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

fn metrics(src: &str) -> Metrics {
    let m = match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    assert!(m.valid, "invalid result for {src:?}");
    m
}

fn close(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-6,
        "{what}: got {got}, expected {want}"
    );
}

fn assert_bbox_error(e: &LangError, line: usize, col: usize, src: &str) {
    assert_eq!((e.line, e.col), (line, col), "position for {src:?}: {e}");
    let msg = e.message.to_lowercase();
    assert!(
        msg.contains("no bounding-box query"),
        "message does not say there is no bounding-box query, {src:?}: {e}"
    );
    let hint = &e.hint;
    assert!(
        !hint.contains("`box`"),
        "hint still suggests `box` for {src:?}: {e}"
    );
    for want in [
        "eval",
        "bbox",
        "cad inspect",
        "--part",
        "XZ",
        "−Y",
        "symmetric=true",
    ] {
        assert!(hint.contains(want), "hint lacks {want:?} for {src:?}: {e}");
    }
}

#[test]
fn bbox_method_names_where_the_bbox_is_printed() {
    for name in ["bbox", "bounding_box", "bounds"] {
        let src = format!("{PROFILE}body = extrude(prof, 20)\nb = body.{name}()\nresult = body\n");
        assert_bbox_error(&err(&src), 3, 10, &src);
    }
}

#[test]
fn bbox_function_names_where_the_bbox_is_printed() {
    for name in ["bbox", "bounding_box", "bounds"] {
        let src = format!("{PROFILE}body = extrude(prof, 20)\nb = {name}(body)\nresult = body\n");
        assert_bbox_error(&err(&src), 3, 5, &src);
    }
}

#[test]
fn other_unknown_names_keep_did_you_mean() {
    let src = "result = boxx(10, 10, 10)\n";
    let e = err(src);
    assert_eq!((e.line, e.col), (1, 10), "{e}");
    assert!(e.message.contains("unknown function `boxx`"), "{e}");
    assert!(e.hint.contains("Did you mean `box`?"), "{e}");
}

#[test]
fn extrude_on_xz_goes_toward_minus_y() {
    let m = metrics(&format!("{PROFILE}result = extrude(prof, 20)\n"));
    close(m.bbox.min[1], -20.0, "y min");
    close(m.bbox.max[1], 0.0, "y max");
    close(m.bbox.min[0], 0.0, "x min");
    close(m.bbox.max[0], 40.0, "x max");
    close(m.bbox.min[2], 0.0, "z min");
    close(m.bbox.max[2], 5.0, "z max");
}

#[test]
fn symmetric_extrude_on_xz_is_centred_on_the_plane() {
    let m = metrics(&format!(
        "{PROFILE}result = extrude(prof, 20, symmetric=true)\n"
    ));
    close(m.bbox.min[1], -10.0, "y min");
    close(m.bbox.max[1], 10.0, "y max");
}

#[test]
fn modeling_card_states_the_xz_extrude_direction() {
    let card = include_str!("../../../skills/cadai-modeling/SKILL.md");
    assert!(
        card.contains("y = −d..0"),
        "the modeling card does not say that `extrude(p, d)` on XZ spans y = −d..0"
    );
    assert!(
        card.contains("−d/2..d/2"),
        "the modeling card does not say that `symmetric=true` spans −d/2..d/2"
    );
}
