//! T278 acceptance checks: `created_by=<name>` where `<name>` is a `+` (union) statement.
//!
//! Provenance of expected values: analytic.
//! - Tool form: the union's operands are copies of `pkt`, so the faces and edges the union
//!   cut are exactly those `created_by=pkt` selects (same items, same indices).
//! - Part form: plate 40 × 40 × 5 (z 0..5) joined with a boss r 5, z −5..15, at (20, 20).
//!   The boss crosses the plate faces z = 0 and z = 5, so the junction is 2 circles of r 5
//!   centred at (20, 20, 0) and (20, 20, 5).
//! - Error position: the `created_by=` argument, at its name (column counted with awk).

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

fn indices(m: &Model<OcctShape>, name: &str) -> Vec<usize> {
    let mut i = m
        .selection(name)
        .unwrap_or_else(|| panic!("no selection `{name}`"))
        .indices
        .clone();
    i.sort_unstable();
    i
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1.0)
}

const UNIONS: [&str; 3] = [
    // Two operands, apart.
    "pkt + pkt.move(20, 0, 0)",
    // Three operands.
    "pkt + pkt.move(20, 0, 0) + pkt.move(0, -10, 0)",
    // Two operands that overlap (r 3, centres 4 apart).
    "pkt + pkt.move(4, 0, 0)",
];

fn pockets(union: &str) -> String {
    format!(
        "plate = box(40, 40, 5)
pkt = cylinder(3, 10).move(10, 20, 2)
pockets = {union}
cut = plate - pockets
"
    )
}

#[test]
fn a_union_used_as_a_cut_tool_selects_what_it_cut() {
    for union in UNIONS {
        let m = ok(&format!(
            "{}eu = cut.edges(created_by=pockets)
ep = cut.edges(created_by=pkt)
fu = cut.faces(created_by=pockets)
fp = cut.faces(created_by=pkt)
result = cut.edges(created_by=pockets).fillet(0.5)
",
            pockets(union)
        ));
        let (eu, ep) = (indices(&m, "eu"), indices(&m, "ep"));
        assert!(!ep.is_empty(), "{union}");
        assert_eq!(eu, ep, "{union}: edges");
        let (fu, fp) = (indices(&m, "fu"), indices(&m, "fp"));
        assert!(!fp.is_empty(), "{union}");
        assert_eq!(fu, fp, "{union}: faces");
        assert!(OcctKernel.is_valid(m.result()).unwrap(), "{union}");
    }
}

const BODY: &str = "plate = box(40, 40, 5)
boss = cylinder(5, 20).move(20, 20, -5)
body = plate + boss
";

#[test]
fn a_union_selected_on_itself_names_its_operands_and_the_junction_form() {
    for (line, col) in [
        ("x = body.edges(created_by=body)", 16),
        ("result = body.fillet(body.edges(created_by=body), 1)", 33),
    ] {
        let e = err(&format!("{BODY}{line}\n"));
        assert_eq!((e.line, e.col), (4, col), "{e}");
        let text = e.to_string();
        for want in [
            "`plate`",
            "`boss`",
            "body.edges(created_by=plate) & body.edges(created_by=boss)",
            "body.edges()",
        ] {
            assert!(text.contains(want), "missing {want:?}: {text}");
        }
    }
    // The junction form, run as written.
    let m = ok(&format!(
        "{BODY}j = body.edges(created_by=plate) & body.edges(created_by=boss)\n"
    ));
    let j = m.selection("j").unwrap();
    assert_eq!(j.items.len(), 2, "{:?}", j.items);
    let mut z: Vec<f64> = j.items.iter().map(|e| e.center[2]).collect();
    z.sort_by(f64::total_cmp);
    for e in &j.items {
        assert_eq!(e.kind, GeomKind::Circle, "{e:?}");
        assert!(close(e.radius.unwrap(), 5.0), "{e:?}");
        assert!(
            close(e.center[0], 20.0) && close(e.center[1], 20.0),
            "{e:?}"
        );
    }
    assert!(close(z[0], 0.0) && close(z[1], 5.0), "{z:?}");
}

#[test]
fn selections_that_matched_before_are_unchanged() {
    // A `+` statement with an inline primitive: its faces carry the statement's tag, so
    // `created_by=body` selects the boss faces outside the plate only: the wall above and
    // below the plate and the 2 end discs, all centred on the boss axis (20, 20).
    let m = ok("plate = box(40, 40, 5)
body = plate + cylinder(5, 20).move(20, 20, -5)
w = body.faces(created_by=body)
");
    let w = m.selection("w").unwrap();
    assert_eq!(w.items.len(), 4, "{:?}", w.items);
    assert!(
        w.items
            .iter()
            .all(|f| close(f.center[0], 20.0) && close(f.center[1], 20.0)),
        "{:?}",
        w.items
    );
    // Tags of the faces of a cut by a union: the primitives only.
    let m = ok(&pockets(UNIONS[0]));
    for f in OcctKernel.faces(m.result()).unwrap() {
        let want = if f.kind == GeomKind::Cylinder || close(f.center[2], 2.0) {
            "pkt"
        } else {
            "plate"
        };
        assert_eq!(f.tags, [want], "{f:?}");
    }
    // A typo and a name that made nothing keep the generic error.
    for name in ["pocketz", "pkt2"] {
        let e = err(&format!(
            "{}pkt2 = pkt.move(0, 100, 0)\nx = cut.faces(created_by={name})\n",
            pockets(UNIONS[0])
        ));
        let text = e.to_string();
        assert!(
            text.contains(&format!("Nothing in the shape is created by `{name}`")),
            "{text}"
        );
    }
}

/// The `keys:` entry of the selector spec names both forms in at most one added line.
#[test]
fn the_spec_names_both_forms_in_one_line() {
    let ebnf = include_str!("../../../grammar/cad.ebnf");
    let start = ebnf
        .find("     keys: type=\"circle\", created_by=")
        .unwrap();
    let end = start + ebnf[start..].find("     Geometry types:").unwrap();
    let entry = &ebnf[start..end];
    assert!(entry.lines().count() <= 6, "{entry}");
    assert!(entry.contains("`+`"), "tool form: {entry}");
    assert!(entry.contains(") & "), "junction form: {entry}");
}

/// On a shape that holds more than the union (cut or joined after it), the part-form error
/// does not claim that the shape is the union; such a selection keeps the generic error.
#[test]
fn a_shape_that_holds_more_than_the_union_keeps_the_generic_error() {
    for tail in [
        "c = body - cylinder(2, 50).move(5, 5, -10)\nx = c.edges(created_by=body)\n",
        "big = body + box(5, 5, 5).move(-5, 0, 0)\nx = big.faces(created_by=body)\n",
    ] {
        let text = err(&format!("{BODY}{tail}")).to_string();
        assert!(
            text.contains("Nothing in the shape is created by `body`"),
            "{tail}: {text}"
        );
        assert!(!text.contains("is that union"), "{tail}: {text}");
    }
}
