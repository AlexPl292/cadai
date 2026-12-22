//! T075 acceptance checks: a fillet whose edges run over a sliver face says so.
//!
//! Provenance:
//! - Side profile on XZ: a 14 high bar (z = 46..60) whose underside turns down into an 8
//!   thick arm with a concave R20 profile fillet at (35, 46). The arm slope is 46 : 40, so the
//!   fillet's tangent line on z = 46 lies at x = 35 - 20 · tan(atan(46 / 40) / 2) = 25.887.
//! - A through window whose left side is the arc r = 26 about the origin has its apex at
//!   x = 26, 0.113 past that tangent line: it cuts a sliver of 0.363 mm² from the R20 face,
//!   centred at about (25.93, 0, 46).
//! - OCCT fails the R2 fillet of the window rim on z = 46 at every radius tried (2, 1.9, 1.5,
//!   1, 0.5, 0.2). build123d 0.14 fails the same way; a raw `BRepFilletAPI_MakeFillet`
//!   gives an invalid compound (task T075 Research).
//! - With the arc r = 25.8 (apex on the flat face) or r = 27 (clearly on the R20 face), the
//!   same selection fillets.
//! - The OCCT failure depends on the CPU architecture (T233): on x86_64 the R2 round over the
//!   sliver works (valid solid, also at 1.9, 1.5, 1, 0.5 and 0.2), and arcs near 26 fail or
//!   work by chance (25.9 and 25.98 fail; 25.92–25.96 and 26.02–26.15 work). So the error
//!   check forces the failure with the kernel fault `FilletFails`; the sliver itself is real
//!   geometry (area 0.3631 on both architectures).

use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

fn source(arc: &str) -> String {
    format!(
        "s = sqrt(40 * 40 + 46 * 46)\n\
         nx = 8 * 46 / s\n\
         nz = 8 * 40 / s\n\
         xb = 35 + nx + 40 * (46 + nz - 8) / 46\n\
         xc = 35 + nx + 40 * (46 + nz - 52) / 46\n\
         side0 = polygon([[-30, 46], [35, 46], [75, 0], [112, 0], [112, 8], [xb, 8], [xc, 52], [112, 52], [112, 60], [-30, 60]], plane=XZ)\n\
         side = side0.fillet2d(20, at=[[35, 46], [75, 0]]).fillet2d(10, at=[[xb, 8], [xc, 52]])\n\
         body = extrude(side, 60, symmetric=true) & extrude(hull([circle(25), circle(12, at=[100, 0])]), 60)\n\
         c = 69 / 0.87\n\
         win = (hull([circle(17), circle(17 - 0.13 * c, at=[c, 0])]) - circle({arc})).fillet2d(5)\n\
         w = body.pocket(win.move(0, 0, 60), through=true)\n\
         f = w.edges(min_z=45, max_z=46.5, min_x=20, max_x=40, min_y=-14, max_y=14).fillet(2)\n"
    )
}

fn err(src: &str) -> LangError {
    err_with(&OcctKernel, src)
}

fn err_with(k: &impl Kernel, src: &str) -> LangError {
    match eval(k, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

/// The points written as "sliver face (...) at (x, y, z)" in `text`.
fn slivers(text: &str) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("sliver face") {
        rest = &rest[i..];
        let at = rest.find(" at (").expect("a place after the sliver face");
        rest = &rest[at + 5..];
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
fn a_fillet_over_a_sliver_names_it() {
    let k = Faulty {
        inner: OcctKernel,
        fault: Fault::FilletFails,
    };
    let e = err_with(&k, &source("26"));
    // `fillet` starts at column 76 of line 12 (counted with awk).
    assert_eq!((e.line, e.col), (12, 76), "{e}");
    let found = slivers(&e.message);
    assert!(!found.is_empty(), "names the sliver face: {e}");
    assert!(
        found
            .iter()
            .any(|p| (p[0] - 25.94).abs() <= 0.2 && (p[2] - 46.0).abs() <= 0.2),
        "the sliver next to the window apex: {found:?} in {e}"
    );
    assert!(
        e.message.contains("width") || e.message.contains("area"),
        "gives its width or area: {e}"
    );
    let hint = e.hint.to_lowercase();
    assert!(!hint.contains("smaller"), "no radius advice: {e}");
    assert!(hint.contains("tangent line"), "names the tangent line: {e}");
    assert!(hint.contains("move"), "tells to move the cut wall: {e}");
}

#[test]
fn the_cut_wall_moved_off_the_tangent_line_fillets() {
    for arc in ["25.8", "27"] {
        let m = eval(&OcctKernel, &source(arc)).unwrap_or_else(|e| panic!("arc {arc}: {e}"));
        assert!(OcctKernel.is_valid(m.result()).unwrap(), "arc {arc}");
    }
}

#[test]
fn a_narrow_face_is_not_blamed_when_a_smaller_radius_works() {
    // A 0.3 high step face next to the selected vertical edges. R6 is too large for the
    // 10 mm block; R0.6 works on the same edges (`cad eval`, measured before T075).
    let src = "part = box(10, 10, 10) + box(10, 5, 10.3)\nf = part.edges(\"|Z\").fillet(6)\n";
    let e = err(src);
    assert!(!e.message.contains("sliver"), "no false alarm: {e}");
    assert!(
        eval(
            &OcctKernel,
            "part = box(10, 10, 10) + box(10, 5, 10.3)\nf = part.edges(\"|Z\").fillet(0.6)\n"
        )
        .is_ok(),
        "the smaller radius works"
    );
}

#[test]
fn spec_and_skill_name_the_sliver() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    assert!(
        spec.contains("sliver"),
        "grammar/cad.ebnf does not name the sliver"
    );
    let skill = include_str!("../../../skills/cadai-modeling/SKILL.md");
    assert!(
        skill.contains("sliver"),
        "the modeling skill does not name the sliver"
    );
}
