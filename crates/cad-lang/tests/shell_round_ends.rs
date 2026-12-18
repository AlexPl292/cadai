//! T111 acceptance checks: a shell that fails where rounds end at sharp corner edges names
//! those edges, not tangent contacts, and gives a way out that works.
//!
//! Provenance:
//! - Corner lines (analytic): the side faces are drafted 12° about XY, so at height z each
//!   wall is inset by s = z·tan 12°. Band corner: plane |x| = 50 − s meets the cone
//!   hypot(x, y + 20) = 60 − s. Plateau corner: |x| = 28 − s meets hypot(x, y + 20) = 40 − s.
//! - Way out volume: oracle `tests/oracle/shell_round_ends.py` (build123d `offset`, OCP
//!   8.0.1, on cadai's STEP of the part before the shell: build123d cannot make its R8
//!   corner fillet), measure.py 33124.64796989072 (Gauss-Kronrod, the oracle's measure
//!   tool; BRepGProp eps 1e-9 gives 33124.02994). Tolerance 1e-4 relative: two integrators
//!   on the oracle's own shape differ by 1.9e-5 (BRepGProp 33124.02994), and the offset
//!   faces of OCCT 7.9.3 and 8.0.1 differ by up to 0.2 mm² per face (T111 Research).

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const PART: &str = "plan = rect(100, 80).move(-50, -80, 0) & circle(60, at=[0, -20])\n\
     inner = rect(56, 60).move(-28, -60, 0) & circle(40, at=[0, -20])\n\
     b0 = extrude(plan, 60)\n\
     b1 = b0.draft(b0.faces() - b0.faces(\"+Z\") - b0.faces(\"-Z\") - b0.faces(\">Y\"), 12, XY)\n\
     band = b1 & sphere(130).move(0, 0, -95)\n\
     p0 = extrude(inner, 60)\n\
     p1 = p0.draft(p0.faces() - p0.faces(\"+Z\") - p0.faces(\"-Z\") - p0.faces(\">Y\"), 12, XY)\n\
     plateau = p1 & sphere(140).move(0, 0, -95)\n\
     base = band + plateau\n";

fn reproducer() -> String {
    format!(
        "{PART}r6 = base.fillet(base.edges(min_z=4, min_length=12, max_y=-1) - base.edges(type=\"other\"), 5)\n\
         part = r6.shell(r6.faces(\"<Z\") + r6.faces(\">Y\"), 3)\n"
    )
}

fn way_out() -> String {
    format!(
        "{PART}r10 = base.fillet(base.edges(type=\"other\"), 8)\n\
         r6 = r10.fillet(r10.edges(min_z=4, min_length=12, max_y=-1) - r10.edges(created_by=r10), 5)\n\
         part = r6.shell(r6.faces(\"<Z\") + r6.faces(\">Y\"), 3)\n"
    )
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// The points "at (x, y, z)" in `text`.
fn points(text: &str) -> Vec<[f64; 3]> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("at (") {
        rest = &rest[i + 4..];
        let Some(end) = rest.find(')') else { break };
        let nums: Vec<f64> = rest[..end]
            .split(", ")
            .filter_map(|n| n.trim().parse().ok())
            .collect();
        if nums.len() == 3 {
            out.push([nums[0], nums[1], nums[2]]);
        }
    }
    out
}

/// True if `p` lies on a corner line of the band or the plateau (within 0.1).
fn on_corner(p: [f64; 3]) -> bool {
    let s = p[2] * 12f64.to_radians().tan();
    let r = p[0].hypot(p[1] + 20.0);
    [(50.0, 60.0), (28.0, 40.0)]
        .iter()
        .any(|&(w, c)| (p[0].abs() - (w - s)).abs() < 0.1 && (r - (c - s)).abs() < 0.1)
}

#[test]
fn rounds_ending_at_sharp_corners_report_no_tangent_contact() {
    let e = err(&reproducer());
    assert!(
        !e.message.contains("tangent contact"),
        "the part has no tangent contact: {e}"
    );
}

#[test]
fn rounds_ending_at_sharp_corners_name_the_corner_edges() {
    let e = err(&reproducer());
    let at = e
        .message
        .find("sharp edge")
        .unwrap_or_else(|| panic!("names the sharp edges: {e}"));
    let named = points(&e.message[at..]);
    assert!(!named.is_empty(), "gives the edge positions: {e}");
    for p in &named {
        assert!(on_corner(*p), "{p:?} is not on a corner line: {e}");
    }
}

#[test]
fn rounds_ending_at_sharp_corners_hint_rounds_the_corners_first() {
    let e = err(&reproducer());
    assert!(
        e.hint.contains("first") && e.hint.contains("larger"),
        "round the corners first, larger than the rounds: {e}"
    );
    assert!(!e.hint.contains("offset2d"), "no cavity cut: {e}");
}

/// Review check: the hint writes the first statement of the way out with the real part name
/// and a selector of the named edges (W: `base.edges(type="other")`, all 4 are "other").
#[test]
fn rounds_ending_at_sharp_corners_hint_names_the_part_and_the_edges() {
    let e = err(&reproducer());
    assert!(
        e.hint.contains("base.fillet(base.edges(type=\"other\"), "),
        "writes the corner round on `base`: {e}"
    );
}

/// The part before the rounds shells: the diagnosis needs it as proof that the rounds
/// cause the failure. Oracle `tests/oracle/shell_cover_base.py` (build123d `offset` on
/// cadai's STEP of `base`; build123d builds the same base, 192237.02770513762, but cannot
/// offset its own): BRepGProp eps 1e-9 / 1e-11 33814.91711727108 / 33814.9171172699.
#[test]
fn the_cover_without_rounds_shells_like_the_oracle() {
    let src = format!("{PART}part = base.shell(base.faces(\"<Z\") + base.faces(\">Y\"), 3)\n");
    let m = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
    let part = m.result();
    assert!(OcctKernel.is_valid(part).unwrap());
    assert_eq!(OcctKernel.metrics(part).unwrap().solids, 1);
    let v = OcctKernel.volume(part).unwrap();
    let expected = 33814.91711727108;
    assert!((v - expected).abs() <= 1e-6 * expected, "{v} vs {expected}");
}

#[test]
fn corners_rounded_first_shell_like_the_oracle() {
    let m = eval(&OcctKernel, &way_out()).unwrap_or_else(|e| panic!("{e}"));
    let part = m.result();
    assert!(OcctKernel.is_valid(part).unwrap());
    assert_eq!(OcctKernel.metrics(part).unwrap().solids, 1);
    let v = OcctKernel.volume(part).unwrap();
    let expected = 33124.64796989072;
    assert!((v - expected).abs() <= 1e-4 * expected, "{v} vs {expected}");
}

/// Review check: a part changed by another operation after the rounds (a thin rib added) is
/// not proven by a shell of the part before the rounds, so the rounds are not blamed.
#[test]
fn a_later_operation_is_not_blamed_on_the_rounds() {
    let e = err("b = box(40, 40, 20)\n\
         r = b.fillet(b.edges(\"|Z\"), 2)\n\
         u = r + box(1, 30, 10).move(20, 5, 20)\n\
         part = u.shell(u.faces(\"<Z\"), 2)\n");
    assert!(
        !e.message.contains("rounds cause"),
        "the rib, not the rounds, follows the shelled base: {e}"
    );
}

/// Review check: the radius in the hint's statement is not a name of the program (here the
/// round statement is `r`, a shape).
#[test]
fn the_hint_radius_is_not_a_program_name() {
    let src = format!(
        "{PART}r = base.fillet(base.edges(min_z=4, min_length=12, max_y=-1) - base.edges(type=\"other\"), 5)\n\
         part = r.shell(r.faces(\"<Z\") + r.faces(\">Y\"), 3)\n"
    );
    let e = err(&src);
    assert!(
        e.hint.contains("base.fillet(base.edges(type=\"other\"), "),
        "the diagnosis still fires: {e}"
    );
    assert!(!e.hint.contains(", r)"), "radius `r` is the shape `r`: {e}");
}
