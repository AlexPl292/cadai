//! T271: the booleans entry of the reference says that `a + b` of disjoint shapes is a tool
//! of separate solids that must be joined to the part or cut, and is an error as the output.
//!
//! Provenance: the acceptance criteria of T271.

use std::process::Command;

fn spec(topic: &str) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(["spec", topic])
        .output()
        .expect("run cad");
    assert!(o.status.success(), "cad spec {topic} failed");
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn spec_booleans_describes_a_disjoint_union_as_a_tool() {
    let out = spec("booleans");
    let flat = out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        !flat.contains("a + b of disjoint shapes is an error"),
        "the old rule is still in:\n{out}"
    );
    let sentence = flat
        .split(". ")
        .find(|s| s.contains("disjoint") && s.contains("separate solids"))
        .unwrap_or_else(|| panic!("no sentence on a disjoint `a + b` in:\n{out}"));
    for w in ["joined", "cut", "output"] {
        assert!(sentence.contains(w), "{sentence:?} lacks {w:?}");
    }
}
