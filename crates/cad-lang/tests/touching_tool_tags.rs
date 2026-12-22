//! T228 acceptance checks: a tool face that only touches the part does not give the part's
//! face the tool's tag or the cut statement's name.
//!
//! Provenance of expected values: analytic.
//! - `u` (box 5 × 5 × 5 at z = 10) stands on the top of `p` (box 40 × 40 × 10): their common
//!   region has zero volume, so `u` removes nothing and makes no face of `c`.
//! - `t` (cylinder r 3 from z = −5 to 25) passes through `p`: it makes one cylinder wall at
//!   (10, 10), bounded by 2 rim circles and 1 seam line
//!   (`crates/cad-kernel/tests/topology.rs`).
//! - The top face of `c` is the top of `p` minus the hole: area 1600 − 9π.

use std::f64::consts::PI;

use cad_core::select::Selection;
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
        Err(e) => e,
    }
}

fn pick<'a>(m: &'a Model<OcctShape>, name: &str) -> &'a Selection {
    m.selection(name)
        .unwrap_or_else(|| panic!("no selection `{name}`"))
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1.0)
}

const TOUCH: &str = "p = box(40, 40, 10)
t = cylinder(3, 30).move(10, 10, -5)
u = box(5, 5, 5).move(20, 20, 10)
c = p - group([t, u])
";

/// The selection `name` holds exactly the wall of the hole of `t`.
fn assert_hole_wall(m: &Model<OcctShape>, name: &str) {
    let s = pick(m, name);
    assert_eq!(s.items.len(), 1, "`{name}`: {:?}", s.items);
    let f = &s.items[0];
    assert_eq!(f.kind, GeomKind::Cylinder, "`{name}`: {f:?}");
    assert!(
        close(f.center[0], 10.0) && close(f.center[1], 10.0),
        "`{name}`: {f:?}"
    );
}

/// The planar face of `faces` with outward normal `normal` whose centre lies on the plane
/// `axis` = `at`.
fn plane_face(faces: &[SubShape], normal: [f64; 3], axis: usize, at: f64) -> &SubShape {
    let found: Vec<&SubShape> = faces
        .iter()
        .filter(|f| {
            f.normal
                .is_some_and(|n| (0..3).all(|i| (n[i] - normal[i]).abs() < 1e-9))
                && close(f.center[axis], at)
        })
        .collect();
    assert_eq!(found.len(), 1, "faces with normal {normal:?}: {faces:?}");
    found[0]
}

#[test]
fn a_touching_tool_creates_nothing() {
    let e = err(&format!("{TOUCH}x = c.faces(created_by=u)\nresult = c\n"));
    assert_eq!(e.line, 5, "{e}");
    let text = e.to_string();
    assert!(
        text.contains("Nothing in the shape is created by `u`"),
        "{text}"
    );
}

#[test]
fn the_cut_and_the_cutting_tool_created_the_hole_wall_only() {
    let m = ok(&format!(
        "{TOUCH}by_cut = c.faces(created_by=c)
by_tool = c.faces(created_by=t)
result = c
"
    ));
    assert_hole_wall(&m, "by_cut");
    assert_hole_wall(&m, "by_tool");
}

#[test]
fn edges_of_the_cut_are_the_rims_and_the_seam() {
    let m = ok(&format!(
        "{TOUCH}rims = c.edges(created_by=c)\nresult = c\n"
    ));
    let s = pick(&m, "rims");
    let circles = s
        .items
        .iter()
        .filter(|e| e.kind == GeomKind::Circle)
        .count();
    let lines = s.items.iter().filter(|e| e.kind == GeomKind::Line).count();
    assert_eq!((circles, lines, s.items.len()), (2, 1, 3), "{:?}", s.items);
    for e in &s.items {
        let off = ((e.center[0] - 10.0).powi(2) + (e.center[1] - 10.0).powi(2)).sqrt();
        assert!(off <= 3.0 + 1e-6, "{e:?}");
    }
}

#[test]
fn the_top_face_has_the_part_tag_only() {
    let m = ok(&format!("{TOUCH}result = c\n"));
    let faces = OcctKernel.faces(m.result()).unwrap();
    let top = plane_face(&faces, [0.0, 0.0, 1.0], 2, 10.0);
    assert!(close(top.size, 1600.0 - 9.0 * PI), "{top:?}");
    assert_eq!(top.tags, ["p"], "{top:?}");
    assert!(top.made_by.is_empty(), "{top:?}");
}

#[test]
fn a_tool_touching_a_side_leaves_the_side_alone() {
    // `s` touches the side x = 40 from outside; `k` cuts a corner pocket.
    let m = ok("p = box(40, 40, 10)
s = box(5, 5, 5).move(40, 10, 0)
k = box(10, 10, 20).move(5, 5, 5)
c = p - s - k
result = c
");
    let faces = OcctKernel.faces(m.result()).unwrap();
    let side = plane_face(&faces, [1.0, 0.0, 0.0], 0, 40.0);
    assert_eq!(side.tags, ["p"], "{side:?}");
    assert!(side.made_by.is_empty(), "{side:?}");
    let floor = plane_face(&faces, [0.0, 0.0, 1.0], 2, 5.0);
    assert!(close(floor.size, 100.0), "{floor:?}");
    assert_eq!(floor.tags, ["k"], "{floor:?}");
    assert!(floor.made_by.contains(&"c".to_string()), "{floor:?}");
}

#[test]
fn a_pocket_floor_flush_with_an_older_floor_keeps_the_pocket_tag() {
    // The pocket floor of `k` and the step floor of `p` lie in z = 5 and become one face.
    let m = ok("p = box(40, 40, 10) - box(20, 40, 5).move(0, 0, 5)
k = box(10, 10, 20).move(15, 15, 5)
c = p - k
by_k = c.faces(created_by=k)
result = c
");
    let f = plane_face(&pick(&m, "by_k").items, [0.0, 0.0, 1.0], 2, 5.0);
    assert!(close(f.size, 20.0 * 40.0 + 5.0 * 10.0), "{f:?}");
    assert_eq!(f.tags, ["k", "p"], "{f:?}");
}
