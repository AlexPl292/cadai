//! T266 acceptance checks: an edge whose two faces meet tangent (a seam where an outline
//! starts at a tangent point) is smooth everywhere cadai classifies edges. The
//! `concave=`/`convex=` filters do not return it, and `fillet` skips it like the other
//! smooth edges (ModelMania 2013, bench run 2026-12-25-1132).
//!
//! Provenance:
//! - Seam positions: the tangent points of the reproducer's outline (R80 arcs tangent to the
//!   R10/R20 arcs, rounded to 5 decimals as the agent wrote them); every seam is a vertical
//!   line of the 12 high plate, its middle at z = 6.
//! - Session case P: no stored value. The fillet with the seam selected must equal the same
//!   fillet without it (`min_z=7, max_z=8` keeps the 8 pocket lines only; this worked on the
//!   base commit dbfd954): the same rounds on the same part. The selection has 13 edges; on
//!   the base commit 4 of them (closed-cylinder seams) were already smooth (its error: "failed
//!   on 9 edges"), so the tangent seam makes 5 smooth skipped.
//! - The 1° crease: atan(0.349 / 20) = 0.99975°. On the base commit dbfd954 its edge at
//!   x = 20, y = 10 is concave, and a R1 fillet of it gives a valid solid.

use cad_kernel::{Concavity, Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

const OUTLINE: &str =
    "outline = polyline([[-67.93498, -9.78446], radius_arc([13.84279, -41.78446], -80), \
     radius_arc([30.61415, -30.92098], 10), radius_arc([19.90547, 1.94223], -80), \
     radius_arc([-9.71429, 17.48235], 20), radius_arc([-67.61905, 9.71242], -80), \
     radius_arc([-67.93498, -9.78446], 10, large=true)])\n\
     plate = extrude(outline, 12)\n";

/// The seams named by the issue (x, y), each a vertical line with its middle at z = 6.
const SEAMS: [[f64; 2]; 3] = [[-67.93, -9.783], [30.614, -30.921], [13.843, -41.784]];

const P_POLYGON: &str = "[[-70, 0], [-67.976, 8.256], [-63.01, 7.201], [-57.989, 6.458], \
     [-52.93, 6.028], [-47.855, 5.915], [-42.783, 6.118], [-37.733, 6.636], [-32.725, 7.467], \
     [-27.778, 8.609], [-22.912, 10.056], [-18.146, 11.804], [-13.498, 13.845], \
     [-8.986, 16.171], [0, 0], [18.413, 1.797], [18.753, -1.141], [19.2, -4.065], \
     [19.753, -6.97], [20.411, -9.854], [21.172, -12.711], [22.038, -15.539], \
     [23.005, -18.334], [24.073, -21.092], [25.24, -23.81], [26.505, -26.483], \
     [27.866, -29.108], [29.322, -31.683], [22, -36], [15.066, -40.917], [10.197, -34.71], \
     [4.751, -29.004], [-1.222, -23.85], [-7.665, -19.298], [-14.518, -15.391], \
     [-21.716, -12.164], [-29.193, -9.648], [-36.878, -7.867], [-44.699, -6.837], \
     [-52.583, -6.569], [-60.456, -7.063], [-68.245, -8.317]]";

const CREASE: &str =
    "p = extrude(polygon([[0, 0], [40, 0], [40, 10], [20, 10], [0, 10.349]]), 10)\n";

fn reduced(tail: &str) -> String {
    format!("{OUTLINE}body = plate + cylinder(10, 20).move(-70, 0, 0)\n{tail}")
}

fn case_p(extra: &str) -> String {
    format!(
        "{OUTLINE}body = plate + cylinder(10, 20).move(-70, 0, 0) + cylinder(20, 20) \
         + cylinder(10, 20).move(22, -36, 0)\n\
         pk = polygon({P_POLYGON}) - circle(83, at=[-48.571429, 87.411763]) \
         - circle(83, at=[99.527350, 9.711158]) - circle(83, at=[-51.414846, -88.060162]) \
         - circle(10, at=[-70, 0]) - circle(20) - circle(10, at=[22, -36])\n\
         pockets = body.pocket(pk.move(0, 0, 12), 9)\n\
         result = pockets.edges(\"|Z\", created_by=pockets{extra}).fillet(1.5)\n"
    )
}

fn model(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected a model for {src:?}, got: {e}"),
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

fn part<'a>(m: &'a Model<OcctShape>, name: &str) -> &'a OcctShape {
    &m.parts.iter().find(|(n, _)| n == name).unwrap().1
}

fn near(c: [f64; 3], p: [f64; 3]) -> bool {
    (0..3).map(|j| (c[j] - p[j]).powi(2)).sum::<f64>().sqrt() < 1e-2
}

/// The volume of the single valid solid of `m`.
fn solid_volume(m: &Model<OcctShape>) -> f64 {
    let k = OcctKernel;
    let s = m.result();
    assert!(k.is_valid(s).unwrap(), "valid");
    assert_eq!(k.solids(s).unwrap().len(), 1, "one solid");
    k.volume(s).unwrap()
}

#[test]
fn tangent_seams_are_neither_concave_nor_convex() {
    let k = OcctKernel;
    let m = model(&reduced("result = body\n"));
    let body = part(&m, "body");
    let edges = k.edges(body).unwrap();
    let conc = k.edge_concavity(body).unwrap();
    for [x, y] in SEAMS {
        let i = edges
            .iter()
            .position(|e| near(e.center, [x, y, 6.0]))
            .unwrap_or_else(|| panic!("no seam edge at ({x}, {y}, 6)"));
        assert_eq!(conc[i], None, "seam at ({x}, {y}) is {:?}", conc[i]);
    }
}

#[test]
fn concave_and_convex_filters_skip_tangent_seams() {
    for key in ["concave", "convex"] {
        let m = model(&reduced(&format!(
            "sel = body.edges({key}=true)\nresult = body\n"
        )));
        let sel = m.selection("sel").unwrap();
        for [x, y] in SEAMS {
            assert!(
                !sel.items.iter().any(|e| near(e.center, [x, y, 6.0])),
                "{key}=true returns the seam at ({x}, {y}): {:?}",
                sel.items
            );
        }
    }
}

#[test]
fn fillet_of_only_the_seam_says_it_is_smooth() {
    let e = err(&reduced(
        "sel = body.edges(\"|Z\", min_x=-68, max_x=-67.8, min_y=-10, max_y=-9.5)\n\
         result = sel.fillet(1)\n",
    ));
    assert!(!e.message.contains("tangent contact"), "{e}");
    assert!(
        e.message.contains("smooth edge") && e.message.contains("no edge with a corner"),
        "{e}"
    );
}

#[test]
fn session_case_p_skips_the_seam() {
    let with_seam = model(&case_p(""));
    let v = solid_volume(&with_seam);
    let echo = with_seam
        .echoes
        .iter()
        .find(|e| e.short.starts_with("select fillet `result`"))
        .expect("fillet echo");
    assert!(
        echo.short.contains(" 8 edges") && echo.short.contains("(5 smooth skipped)"),
        "{}",
        echo.short
    );
    let without = solid_volume(&model(&case_p(", min_z=7, max_z=8")));
    assert!(
        (v - without).abs() <= 1e-9 * without,
        "volume {v} vs {without}"
    );
}

#[test]
fn one_degree_crease_stays_a_corner() {
    let k = OcctKernel;
    let m = model(&format!("{CREASE}result = p\n"));
    let p = part(&m, "p");
    let edges = k.edges(p).unwrap();
    let conc = k.edge_concavity(p).unwrap();
    let i = edges
        .iter()
        .position(|e| near(e.center, [20.0, 10.0, 5.0]))
        .expect("crease edge");
    assert_eq!(conc[i], Some(Concavity::Concave));
    let r = model(&format!(
        "{CREASE}result = p.edges(\"|Z\", concave=true).fillet(1)\n"
    ));
    solid_volume(&r);
}
