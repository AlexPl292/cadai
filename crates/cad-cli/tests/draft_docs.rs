//! T270: the `draft` entry of the reference says how the volume changes with the draft
//! direction, and names the result line of `cad eval`.
//!
//! Provenance: the acceptance criteria of T270. With the neutral plane at a pocket's opening,
//! a pocket that gets wider toward the opening keeps the opening and shrinks the floor, so
//! the part gains volume; an outer wall drafted about its base leans in, so the part loses
//! volume (analytic values in `crates/cad-lang/tests/draft_result_line.rs`).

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
fn spec_draft_says_which_way_the_volume_changes() {
    let out = spec("draft");
    let flat = out.split_whitespace().collect::<Vec<_>>().join(" ");
    let sentence = flat
        .split(". ")
        .find(|s| s.contains("opening") && s.contains("gain") && s.contains("lose"))
        .unwrap_or_else(|| {
            panic!("no sentence on the pocket opening with `gain` and `lose` in:\n{out}")
        });
    assert!(sentence.contains("pocket"), "{sentence}");
    assert!(sentence.contains("outer wall"), "{sentence}");
    assert!(sentence.contains("floor"), "{sentence}");
}

#[test]
fn spec_draft_names_the_result_line() {
    let out = spec("draft");
    assert!(
        out.contains("open toward"),
        "cad spec draft does not name the `open toward` result line:\n{out}"
    );
}
