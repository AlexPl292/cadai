//! T213: the language reference and the modeling card say that `at=` of `rect` is its centre.
//!
//! Provenance of expected values: the acceptance criteria of T213.

use std::path::Path;
use std::process::Command;

#[test]
fn spec_entry_of_rect_names_at_as_the_centre() {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(["spec", "rect"])
        .output()
        .expect("run cad");
    assert!(o.status.success(), "cad spec rect failed");
    let out = String::from_utf8_lossy(&o.stdout);
    let entry = &out[out.find("rect(").expect("the `rect(` entry")..];
    let entry = entry.split("more: cad spec").next().unwrap();
    assert!(entry.contains("at="), "{out}");
    assert!(entry.contains("centre"), "{out}");
    // The rule without `at=` stays documented.
    assert!(entry.contains("corner at the plane origin"), "{out}");
}

#[test]
fn modeling_card_names_at_of_rect_as_the_centre() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md");
    let card = std::fs::read_to_string(path).expect("read the skill");
    let (_, rest) = card.split_once("`rect(").expect("`rect(` in the card");
    // The text on `rect` ends where the next profile starts.
    let (rect, _) = rest.split_once("`circle`").expect("`circle` after `rect(`");
    assert!(rect.contains("at="), "{rect}");
    assert!(rect.contains("centre"), "{rect}");
}
