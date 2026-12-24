//! T258 acceptance checks: a fillet that runs into a tangent junction names an earlier round
//! only when a face that round made ends at the junction, not when the round only trimmed a
//! face there (and so tagged its edges).
//!
//! Provenance: ModelMania 2008 (bench run 2026-12-24-1250, session `cadai-job-17354-0`),
//! reduced. `r4` rounds the hub foot (four tori within 22 mm of the hub axis z). The web's
//! arm side is the arc R175.1 about C = (-28.6175, 190.3609); the ring's end round is R12
//! about (89.2215, 45.1612). The centres are 187.0000 apart; the circles meet at
//! (80.55683, 53.46321), 7.65° off tangent (analytic). `plate_r`'s R2 rounds of the arm
//! side end at that junction; no face of `r4` is there.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const HEAD: &str = "hub = cylinder(17.5, 30)\n\
     plate_p = polyline([[0, -17.4], [99.849, -17.4], [99.849, -5.5], [89.2215, 45.1612], [81.7226, 54.4012], radius_arc([-2.5867, 17.2067], -175.1), [0, 0]], plane=XY.offset(16))\n\
     plate = extrude(plate_p, 8)\n";
const PLATE_R: &str = "plate_r = plate.fillet(plate.edges(\"#Z\"), 2)\n";
const RING: &str = "ro = polyline([[111.8305, -6.16], radius_arc([99.928, 50.5805], 112), radius_arc([83.8021, 55.8678], 12), radius_arc([78.5149, 39.7418], 12), radius_arc([87.8668, -4.84], -88), radius_arc([99.1886, -17.4818], 12), radius_arc([111.8305, -6.16], 12)], plane=XY.offset(12))\n\
     ring = extrude(ro, 16)\n";
const R4: &str = "r4 = body.fillet(body.edges(created_by=hub, type=\"circle\") & body.edges(created_by=plate), 4)\n";

/// The analytic junction of the arm side and the ring's end round (x, y).
const JUNCTION: [f64; 2] = [80.5568, 53.4632];

fn r1() -> String {
    format!(
        "{HEAD}{PLATE_R}{RING}body = hub + plate_r + ring\n{R4}\
         e = r4.edges(created_by=ring, concave=true, min_z=15.9, max_z=24.1)\n\
         result = r4.fillet(e, 2)\n"
    )
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// Every listed junction point `tangent junction at (x, y, z)` in `text`.
fn points(text: &str) -> Vec<[f64; 3]> {
    text.split("tangent junction at (")
        .skip(1)
        .filter_map(|s| {
            let v: Vec<f64> = s
                .split(')')
                .next()?
                .split(',')
                .map(|n| n.trim().parse().ok())
                .collect::<Option<_>>()?;
            (v.len() == 3).then(|| [v[0], v[1], v[2]])
        })
        .collect()
}

fn at_junction(p: &[f64; 3]) -> bool {
    (p[0] - JUNCTION[0]).abs() <= 0.01 && (p[1] - JUNCTION[1]).abs() <= 0.01
}

#[test]
fn a_round_that_only_trimmed_a_face_at_the_junction_is_not_named() {
    let e = err(&r1());
    let text = format!("{} {}", e.message, e.hint);
    assert!(!text.contains("r4"), "names no `r4`: {e}");
    assert!(text.contains("tangent junction"), "{e}");
    assert!(points(&text).iter().any(at_junction), "junction point: {e}");
}

/// Guard: without `r4`, the round whose own faces end at the junction (`plate_r`) is named.
#[test]
fn the_round_whose_face_ends_at_the_junction_is_named() {
    let src = format!(
        "{HEAD}{PLATE_R}{RING}body = hub + plate_r + ring\n\
         e = body.edges(created_by=ring, concave=true, min_z=15.9, max_z=24.1)\n\
         result = body.fillet(e, 2)\n"
    );
    let e = err(&src);
    let text = format!("{} {}", e.message, e.hint);
    assert!(
        text.contains("at the end of a face that `plate_r` made"),
        "{e}"
    );
    assert!(points(&text).iter().any(at_junction), "junction point: {e}");
}

/// Guard (the issue's R2): the web edges also run along `r4`'s own tori to the hub wall,
/// where the torus ends tangent to it at z = 12 and 28 (r = 17.5). `r4` is named there, and
/// only with those points, never with the ring junction.
#[test]
fn a_round_named_for_its_own_faces_lists_only_their_junctions() {
    let src = format!(
        "{HEAD}{RING}body = hub + plate + ring\n{R4}\
         e = r4.edges(created_by=plate, min_z=15.9, max_z=16.1) + r4.edges(created_by=plate, min_z=23.9, max_z=24.1) - r4.edges(created_by=r4)\n\
         result = r4.fillet(e, 2)\n"
    );
    let e = err(&src);
    let text = format!("{} {}", e.message, e.hint);
    assert!(text.contains("tangent junction"), "{e}");
    let ps = points(&text);
    if text.contains("`r4` made") {
        assert!(!ps.is_empty(), "{e}");
        for p in &ps {
            let r = (p[0] * p[0] + p[1] * p[1]).sqrt();
            assert!(r <= 22.0, "point {p:?} is not at the hub: {e}");
        }
    } else {
        assert!(!text.contains("made (an earlier"), "names no round: {e}");
        assert!(ps.iter().any(at_junction), "junction point: {e}");
    }
}

/// The hub junction of the guard above is `r4`'s: the hint's order (the hub foot circles and
/// the arm side's bottom edge in one statement on `body`) gives a valid solid.
#[test]
fn the_one_statement_order_works_at_the_hub() {
    let src = format!(
        "{HEAD}{RING}body = hub + plate + ring\n\
         e = (body.edges(created_by=hub, type=\"circle\") & body.edges(created_by=plate)) + body.edges(created_by=plate, min_z=15.9, max_z=16.1, type=\"circle\", radius=175.1)\n\
         result = body.fillet(e, 2)\n"
    );
    let m = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
    assert_eq!(OcctKernel.solids(m.result()).unwrap().len(), 1);
}
