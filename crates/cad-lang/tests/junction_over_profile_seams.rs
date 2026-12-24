//! T259 acceptance checks: a failed fillet names the tangent junction on its chain, not the
//! smooth seams of one profile further along it.
//!
//! Provenance (analytic):
//! - The web plate (z 16..24) has an opening with an R2 corner between the line y = −3.5 and
//!   the inside of the R88 circle. The corner centre is at (√(86² − 1.5²), −1.5) =
//!   (85.98692, −1.5); its tangent point on R88 is that centre × 88/86 =
//!   (87.98661, −1.53488). The web top is z = 16 + 8 = 24. The ring (R88..R112, z 12..28)
//!   meets the web along R88: there the convex web top edge of the corner round continues
//!   tangentially into the concave web-to-ring edge.
//! - The far end of the opening edge (an R189 arc into an R6.9937 arc into the line, all of
//!   the `plate` profile) is a smooth seam. On `plate` alone the same line rounds (regression
//!   guard, passes at d7799b0), and without the corner `fillet2d` the body round works.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const PROFILE: &str = "polyline([[30.4937, -3.5], [100, -3.5], [100, 51.8744], \
     radius_arc([28.3844, 10.1617], -189), radius_arc([30.4937, -3.5], 6.9937)], plane=pz) \
     & circle(88, plane=pz)";

const SELECT: &str = "edges(min_y=-3.6, max_y=-3.4, type=\"line\", min_z=23.9)";

/// The reproducer, with the opening `op` and the fillet statement `last`.
fn model(op: &str, last: &str) -> String {
    format!(
        "pz = XY.offset(16)\n\
         op = {op}\n\
         plate = extrude((rect(100, 62.4, at=[50, 13.8], plane=pz) & circle(100, plane=pz)) - op, 8)\n\
         ring = extrude((circle(112) - circle(88)) & rect(112, 62.4, at=[56, 13.8]), 16).move(0, 0, 12)\n\
         body = plate + ring\n\
         {last}\n"
    )
}

fn corner_op() -> String {
    format!("fillet2d({PROFILE}, 2, at=[87.9304, -3.5])")
}

fn body_round() -> String {
    format!("result = body.fillet(body.{SELECT}, 2)")
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

fn assert_one_valid_solid(src: &str) {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected success: {e}"));
    let met = OcctKernel.metrics(m.result()).expect("metrics");
    assert!(met.valid, "valid result");
    assert_eq!(met.solids, 1, "one solid");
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

#[test]
fn names_the_junction_not_the_profile_seams() {
    let e = err(&model(&corner_op(), &body_round()));
    let text = format!("{} {}", e.message, e.hint);
    assert!(!text.contains("tangent contact"), "no tangent contact: {e}");
    assert!(
        text.contains("tangent junction"),
        "names a tangent junction: {e}"
    );
    let expected = [87.98661, -1.53488, 24.0];
    let found = junctions(&e.message);
    assert!(
        found
            .iter()
            .any(|p| (0..3).all(|j| (p[j] - expected[j]).abs() <= 1e-3)),
        "names the junction at {expected:?}, found {found:?}: {e}"
    );
}

#[test]
fn line_rounds_on_the_plate_alone() {
    let src = model(
        &corner_op(),
        &format!("result = plate.fillet(plate.{SELECT}, 2)"),
    );
    assert_one_valid_solid(&src);
}

#[test]
fn body_rounds_without_the_corner_round() {
    let src = model(&format!("({PROFILE})"), &body_round());
    assert_one_valid_solid(&src);
}
