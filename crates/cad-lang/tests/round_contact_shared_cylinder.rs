//! T093 acceptance checks: the round-in-round contact hint names a change that works when the
//! convex face shares its cylinder with another face, and does not call a concave profile
//! arc a hole.
//!
//! Provenance (ModelMania 2012 Phase 2 lever, dimensions from the drawing):
//! - Outline: R6 end at (0, 30); lines y = 36 and y = 24; R100 top arc tangent to y = 36 and
//!   inside-tangent to the R9 around (100, 0): centre (100 − √(91² − 64²), −64); R9 around
//!   the holes (76, 0) and (100, 0); R15 between them, centre (88, −√(24² − 12²)); the bottom
//!   arc of radius R tangent to y = 24 and outside-tangent to the R9 around (76, 0): centre
//!   (76 − √((R + 9)² − (24 − R)²), 24 − R). Tangent points = centre + radius · unit vector
//!   between centres; arc middle points halfway in angle. Computed with Python `math`
//!   (6 decimals) for R = 30 and R = 29.999.
//! - Contact: the R30 arc touches the R9 at (76, 0) + 9·(C30 − (76, 0))/39 =
//!   (67.1071, −1.3846); the R9 boss cylinder (z 0..24) meets the R20 transition faces
//!   (centres z = 36 and z = −12 at x = 63) above and below the arm: z = 36 − √(20² −
//!   (67.1071 − 63)²) = 16.4262 and 24 − 16.4262 = 7.5738.
//! - The boss shares the cylinder of the profile's R9 arc, so a smaller boss leaves a 0.001
//!   step: measured with `cad eval` in the T093 dry run (boss 8.999: 18 edges fail alone;
//!   R29.999: valid). No volume value: build123d (OCP 8.0.1) fails the same fillet even on
//!   cadai's exported shape, so the follow-the-hint check asserts validity only.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

/// The lever with the bottom arc `low` (two arc items of the polyline: R9 to the tangent
/// point, then the bottom arc to the line y = 24) and boss radius `boss`.
fn lever(low: &str, boss: &str) -> String {
    format!(
        "outline = polyline([[0, 36], [35.308424, 36.000000],\n\
         arc([73.824868, 28.284796], [106.398068, 6.329670]),\n\
         arc([107.125433, -5.498018], [95.500000, -7.794229]),\n\
         arc([88.000000, -5.784610], [80.500000, -7.794229]),\n\
         {low}\n\
         [0, 24], arc([-6, 30], [0, 36])])\n\
         body = extrude(outline, 24)\n\
         top = polyline([[-10, 16], [63, 16], arc([71.944272, 18.111456], [79, 24]), [79, 30], [-10, 30], [-10, 16]], plane=XZ)\n\
         cuttop = extrude(top, 200, symmetric=true)\n\
         cutbot = cuttop.mirror(plane(origin=[0, 0, 12], normal=Z))\n\
         boss = move(cylinder({boss}, 24), 76, 0, 0)\n\
         slot = move(box(60, 100, 8), 82, -50, 8)\n\
         holes = group([move(cylinder(4.5, 30), 76, 0, -2), move(cylinder(4.5, 30), 100, 0, -2)])\n\
         lever = body - cuttop - cutbot + boss - slot - holes\n\
         red = lever.edges() - lever.edges(radius=4.5) - lever.edges(\"|Y\", min_x=78, max_x=80)\n\
         result = lever.fillet(red, 2)\n"
    )
}

const R30: &str = "arc([72.114762, -8.118185], [67.107147, -1.384615]),\n\
                   arc([56.977611, 16.786636], [37.464302, 24.000000]),";
const R29_999: &str = "arc([72.114673, -8.118142], [67.107116, -1.384420]),\n\
                       arc([56.978067, 16.786662], [37.465159, 24.000000]),";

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
fn lever_contact_hint_puts_the_working_change_first() {
    let e = err(&lever(R30, "9"));
    // `fillet` in `result = lever.fillet(red, 2)` on line 17 (the `{low}` item spans 2).
    assert_eq!((e.line, e.col), (17, 16), "{e}");
    let found = contacts(&e.message);
    for p in [[67.1071, -1.3846, 16.4262], [67.1071, -1.3846, 7.5738]] {
        assert!(names(&found, p), "names the contact {p:?}: {e}");
    }
    let works = e
        .hint
        .find("29.999")
        .unwrap_or_else(|| panic!("names the R30 change: {e}"));
    if let Some(fails) = e.hint.find("8.999") {
        assert!(
            works < fails,
            "the boss change fails here; the working change comes first: {e}"
        );
    }
}

#[test]
fn lever_contact_hint_names_the_faces_by_their_statements() {
    let e = err(&lever(R30, "9"));
    assert!(
        !e.hint.contains("hole"),
        "the concave R30 face is a profile arc, not a hole: {e}"
    );
    assert!(
        e.hint.contains("`body`"),
        "names the statement that made the R30 arc: {e}"
    );
}

/// Review check: the R30 arc is named by `body` alone (the `boss` cylinder has no R30 face),
/// and the R9 face by `boss` or `body`.
#[test]
fn lever_contact_hint_names_only_the_statement_of_each_face() {
    let e = err(&lever(R30, "9"));
    assert!(
        e.hint.contains("radius 30 of `body` →"),
        "the R30 arc is named by `body` only: {e}"
    );
    assert!(
        e.hint.contains("radius 9 of `boss`") || e.hint.contains("radius 9 of `body`"),
        "the R9 face is named by its statement: {e}"
    );
}

#[test]
fn lever_follows_the_hint() {
    let m = eval(&OcctKernel, &lever(R29_999, "9")).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
}
