//! T215 acceptance checks: `created_by=<name>` for a statement that moves, groups or cuts
//! shapes made by other statements.
//!
//! Provenance of expected values: analytic.
//! - Plate 40 × 40 × 10 minus two through holes r 3: V = 16000 − 2·π·9·10. A 45° chamfer of
//!   leg s on a hole rim removes a ring with a right-triangle section of area s²/2, whose
//!   centroid is at radius r + s/3 (Pappus): 2π·(r + s/3)·s²/2 per rim.
//! - A through hole has 1 cylinder wall and 3 edges: 2 rim circles and the seam line
//!   (`crates/cad-kernel/tests/topology.rs`).
//! - Hole centres come from the `move`, `rotate` and `mirror` of the program.

use std::f64::consts::PI;

use cad_core::select::Selection;
use cad_kernel::{GeomKind, Kernel, OcctKernel, OcctShape};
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

/// The selection `name` holds exactly the walls of vertical holes centred at `at`.
fn assert_walls(m: &Model<OcctShape>, name: &str, at: &[[f64; 2]]) {
    let s = pick(m, name);
    assert_eq!(s.items.len(), at.len(), "`{name}`: {:?}", s.items);
    for c in at {
        assert!(
            s.items.iter().any(|f| f.kind == GeomKind::Cylinder
                && close(f.center[0], c[0])
                && close(f.center[1], c[1])),
            "`{name}`: no wall at {c:?}: {:?}",
            s.items
        );
    }
}

/// The selection `name` holds the edges of `holes` through holes: 2 rims and 1 seam each.
fn assert_hole_edges(m: &Model<OcctShape>, name: &str, holes: usize) {
    let s = pick(m, name);
    let circles = s.items.iter().filter(|e| e.kind == GeomKind::Circle);
    assert_eq!(circles.count(), 2 * holes, "`{name}`: {:?}", s.items);
    assert_eq!(s.items.len(), 3 * holes, "`{name}`: {:?}", s.items);
}

const DRILLED: &str = "p = box(40, 40, 10)
h = cylinder(3, 30).move(10, 10, -5)
hs = group([h, h.move(20, 20, 0)])
c = p - hs
";

fn chamfered_volume() -> f64 {
    let (r, s) = (3.0, 0.5);
    let ring = 2.0 * PI * (r + s / 3.0) * s * s / 2.0;
    16000.0 - 2.0 * PI * r * r * 10.0 - 4.0 * ring
}

#[test]
fn rims_of_a_group_and_of_a_cut_chamfer() {
    for name in ["hs", "c"] {
        let m = ok(&format!(
            "{DRILLED}result = c.edges(created_by={name}).chamfer(0.5)\n"
        ));
        let got = OcctKernel.metrics(m.result()).unwrap();
        assert!(got.valid && got.solids == 1);
        let want = chamfered_volume();
        assert!(close(got.volume, want), "{name}: {} != {want}", got.volume);
    }
}

#[test]
fn a_cut_statement_made_the_faces_of_its_tool_only() {
    let m = ok(&format!(
        "{DRILLED}by_group = c.edges(created_by=hs)
by_cut = c.edges(created_by=c)
walls = c.faces(created_by=c)
"
    ));
    assert_hole_edges(&m, "by_group", 2);
    assert_eq!(pick(&m, "by_group").indices, pick(&m, "by_cut").indices);
    assert_walls(&m, "walls", &[[10.0, 10.0], [30.0, 30.0]]);
}

#[test]
fn every_tool_of_a_cut_statement_counts_and_a_moved_base_does_not() {
    for cut in [
        "p - h - h2",
        "p.move(0, 0, 1) - h - h2",
        "difference(difference(p, h), h2)",
        "p - group([h, h2])",
    ] {
        let m = ok(&format!(
            "p = box(40, 40, 10)
h = cylinder(3, 30).move(10, 10, -5)
h2 = h.move(20, 20, 0)
c = {cut}
walls = c.faces(created_by=c)
"
        ));
        assert_walls(&m, "walls", &[[10.0, 10.0], [30.0, 30.0]]);
    }
}

#[test]
fn a_moved_copy_has_its_own_name() {
    let m = ok("p = box(40, 40, 10)
h = cylinder(3, 30).move(10, 10, -5)
h2 = h.move(20, 20, 0)
c = p - h - h2
second = c.faces(created_by=h2)
second_edges = c.edges(created_by=h2)
both = c.faces(created_by=h)
");
    assert_walls(&m, "second", &[[30.0, 30.0]]);
    assert_hole_edges(&m, "second_edges", 1);
    assert!(pick(&m, "second_edges")
        .items
        .iter()
        .all(|e| e.center[0] > 20.0));
    // The copy also comes from the primitive of `h`.
    assert_walls(&m, "both", &[[10.0, 10.0], [30.0, 30.0]]);
}

#[test]
fn each_way_to_copy_names_its_result() {
    // `h` at (10, 10); the plate spans −40..40 in x and y.
    let cases: &[(&str, &[[f64; 2]])] = &[
        ("h.move(5, 0, 0)", &[[15.0, 10.0]]),
        ("move(h, 5, 0, 0)", &[[15.0, 10.0]]),
        ("h.rotate(90, axis=Z)", &[[-10.0, 10.0]]),
        ("mirror(h, YZ)", &[[-10.0, 10.0]]),
        ("h.pattern_linear(X, 1, 15)", &[[10.0, 10.0]]),
        ("h.pattern_linear(X, 2, 15)", &[[10.0, 10.0], [25.0, 10.0]]),
        ("h.pattern_circular(2)", &[[10.0, 10.0], [-10.0, -10.0]]),
        (
            "group([h, h.rotate(180, axis=Z)])",
            &[[10.0, 10.0], [-10.0, -10.0]],
        ),
    ];
    for (copy, at) in cases {
        let m = ok(&format!(
            "p = box(80, 80, 10, center=true)
h = cylinder(3, 30, center=true).move(10, 10, 0)
other = cylinder(3, 30, center=true).move(0, -30, 0)
t = {copy}
c = p - t - other
walls = c.faces(created_by=t)
"
        ));
        assert_walls(&m, "walls", at);
    }
}

/// The three forms of the bench sessions, reduced to holes.
#[test]
fn names_of_the_bench_programs_select() {
    // A group with rotated copies, as a tool.
    let m = ok("p = cylinder(30, 10)
cav = cylinder(3, 30).move(20, 0, -5)
cavs = group([cav, cav.rotate(120, Z), cav.rotate(240, Z)])
c = p - cavs
walls = c.faces(created_by=cavs)
");
    let (x, y) = (20.0 * 0.5, 20.0 * 0.75_f64.sqrt());
    assert_walls(&m, "walls", &[[20.0, 0.0], [-x, y], [-x, -y]]);

    // A cut with a group of a tool and its mirror image.
    let m = ok("holes = box(80, 40, 10, center=true)
tool = cylinder(3, 30, center=true).move(20, 0, 0)
hooks = holes - group([tool, mirror(tool, YZ)])
walls = hooks.faces(created_by=hooks)
");
    assert_walls(&m, "walls", &[[20.0, 0.0], [-20.0, 0.0]]);

    // A cut with a turned tool: the box spans z −2..98, after the half turn −98..2. In the
    // plate it leaves a slot from below: two side walls and the slot end at z = 2. It is
    // longer than the plate, so it has no end walls.
    let m = ok("body = box(40, 40, 10, center=true)
win0 = box(100, 4, 100, center=true).move(0, 0, 48)
a = 180
cut1 = body - win0.rotate(a, axis=Y)
made = cut1.faces(created_by=cut1)
");
    let made = pick(&m, "made");
    assert_eq!(made.items.len(), 3, "{:?}", made.items);
    assert!(made.items.iter().all(|f| f.kind == GeomKind::Plane));
    assert!(made.items.iter().any(|f| close(f.center[2], 2.0)));
}

#[test]
fn the_name_stays_through_later_statements() {
    let m = ok(&format!(
        "{DRILLED}d = c.edges(\"|Z\", type=\"line\", max_x=1).fillet(2)
e = d.move(100, 0, 0)
walls = e.faces(created_by=hs)
cut_walls = e.faces(created_by=c)
"
    ));
    let at = [[110.0, 10.0], [130.0, 30.0]];
    assert_walls(&m, "walls", &at);
    assert_walls(&m, "cut_walls", &at);
}

#[test]
fn a_name_that_already_matches_does_not_match_more() {
    // `c` makes the first hole's cylinder itself and cuts with the moved `h2` too.
    let m = ok("p = box(40, 40, 10)
h = cylinder(3, 30)
h2 = h.move(30, 30, -5)
c = p - cylinder(3, 30).move(10, 10, -5) - h2
own = c.faces(created_by=c)
plate = c.faces(created_by=p)
moved = c.faces(created_by=h2)
");
    assert_walls(&m, "own", &[[10.0, 10.0]]);
    assert_walls(&m, "moved", &[[30.0, 30.0]]);
    assert_eq!(pick(&m, "plate").items.len(), 6);
}

#[test]
fn a_name_that_made_nothing_stays_an_error() {
    // The hole of `h2` is there in `c`; `d` cuts that corner away.
    let src = "p = box(40, 40, 10)
h = cylinder(3, 30).move(10, 10, -5)
h2 = h.move(20, 20, 0)
c = p - h - h2
there = c.faces(created_by=h2)
corner = box(20, 20, 30).move(20, 20, -5)
d = c - corner
";
    assert_walls(&ok(src), "there", &[[30.0, 30.0]]);
    for name in ["h2", "h3"] {
        let e = err(&format!("{src}x = d.faces(created_by={name})\n"));
        assert_eq!(e.line, 8, "{e}");
        let text = e.to_string();
        assert!(
            text.contains(&format!("Nothing in the shape is created by `{name}`")),
            "{text}"
        );
    }
}

#[test]
fn features_and_tags_name_the_primitives_only() {
    let m = ok(&format!("{DRILLED}walls = c.faces(created_by=hs)\n"));
    assert_walls(&m, "walls", &[[10.0, 10.0], [30.0, 30.0]]);
    let faces = OcctKernel.faces(m.result()).unwrap();
    for f in &faces {
        let want = if f.kind == GeomKind::Cylinder {
            "h"
        } else {
            "p"
        };
        assert_eq!(f.tags, [want], "{f:?}");
    }
}

/// A group or a pattern of one shape is that shape: selections of either name fit both.
#[test]
fn a_group_of_one_keeps_the_selections_of_its_member() {
    // A 40 × 40 × 10 box, open at the top, walls 1 inside: 16000 − 38·38·9.
    let shell = 16000.0 - 38.0 * 38.0 * 9.0;
    for one in ["group([a])", "a.pattern_linear(X, 1, 5)"] {
        for (src, of) in [("a", "b"), ("b", "a")] {
            let m = ok(&format!(
                "a = box(40, 40, 10)
f = a.faces(\">Z\")
b = {one}
g = {src}.faces(\">Z\")
c = b.shell(f, 1)
d = {of}.shell(g, 1)
"
            ));
            for name in ["c", "d"] {
                let part = &m.parts.iter().find(|(n, _)| n == name).unwrap().1;
                let v = OcctKernel.metrics(part).unwrap().volume;
                assert!(close(v, shell), "{one}, {name}: {v} != {shell}");
            }
        }
    }
}

#[test]
fn a_typo_of_a_group_name_gets_a_suggestion() {
    let e = err(&format!("{DRILLED}x = c.faces(created_by=hsx)\n"));
    let text = e.to_string();
    assert!(
        text.contains("Nothing in the shape is created by `hsx`"),
        "{text}"
    );
    assert!(text.contains("Did you mean `hs`?"), "{text}");
}
