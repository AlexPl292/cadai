//! T081 acceptance checks: the errors name the way out for round walls.
//! (1) `"#Z"` drops cylinder walls along Z; the hint names `type="cylinder"`.
//! (2) `full_round` of a rib top that ends at a conical boss names the order: round the rib
//!     before the boss is added. (A cylindrical boss is a valid round end.)
//! No expected geometric values: the checks assert error text only.

use cad_kernel::OcctKernel;
use cad_lang::{eval, LangError};

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

const RIB_AT_BOSS: &str = "plate = box(40, 20, 5)\n\
                           rib = translate(box(25, 4, 10), 5, 8, 5)\n\
                           boss = translate(cone(6, 4, 20), 30, 10, 0)\n\
                           part = plate + rib + boss\n\
                           result = part.faces(\"+Z\", created_by=rib).full_round()\n";

#[test]
fn perpendicular_filter_on_a_cylinder_names_the_type_filter() {
    let e = err("c = cylinder(15, 25)\nresult = c.faces(\"#Z\")\n");
    assert!(e.hint.contains("type=\"cylinder\""), "{e}");
    assert!(e.hint.contains("%CYLINDER"), "{e}");
}

#[test]
fn perpendicular_filter_without_round_walls_keeps_its_hint() {
    // Before "#Z" only the top plane is left: no round wall was removed.
    let e = err("c = cylinder(15, 25)\nresult = c.faces(\"+Z\", \"#Z\")\n");
    assert!(!e.hint.contains("type=\"cylinder\""), "{e}");
    let e = err("b = box(10, 10, 10)\nresult = b.faces(\"+Z\", \"#Z\")\n");
    assert!(!e.hint.contains("type=\"cylinder\""), "{e}");
}

#[test]
fn full_round_at_a_round_boss_names_the_order() {
    let e = err(RIB_AT_BOSS);
    assert_eq!(e.line, 5, "{e}");
    let text = e.to_string();
    assert!(text.contains("not planar"), "{e}");
    assert!(text.contains("before the boss"), "{e}");
}

#[test]
fn other_full_round_errors_do_not_name_the_order() {
    let e = err("c = cylinder(5, 10)\nresult = c.face(\">Z\").full_round()\n");
    assert!(!e.to_string().contains("before the boss"), "{e}");
}

#[test]
fn skill_draft_line_names_round_walls() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../skills/cadai-modeling/SKILL.md"
    );
    let skill = std::fs::read_to_string(path).unwrap();
    let line = skill
        .lines()
        .find(|l| l.starts_with("- Draft:"))
        .expect("skill has no `- Draft:` line");
    assert!(line.contains("type=\"cylinder\""), "{line}");
}
