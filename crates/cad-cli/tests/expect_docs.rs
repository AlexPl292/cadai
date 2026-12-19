//! T135: the short skills tell the agent to write expectations from the drawing first, and the
//! language reference documents `expect` and `material`.
//!
//! Provenance of expected values: the acceptance criteria of T135 (skills mention the two
//! statements; `cad spec <topic>` finds them).

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn skill(name: &str) -> String {
    std::fs::read_to_string(root().join("skills").join(name).join("SKILL.md"))
        .unwrap_or_else(|e| panic!("skill {name}: {e}"))
}

#[test]
fn modeling_skill_shows_expect_and_material() {
    let s = skill("cadai-modeling");
    assert!(s.contains("expect("), "cadai-modeling lacks expect(");
    assert!(s.contains("material("), "cadai-modeling lacks material(");
}

#[test]
fn drawing_skill_says_to_write_expectations_first() {
    let s = skill("cadai-from-drawing");
    assert!(
        s.lines()
            .any(|l| l.contains("expect(") && l.to_lowercase().contains("first")),
        "no line in cadai-from-drawing says to write expect(...) first"
    );
    assert!(
        s.contains("material("),
        "cadai-from-drawing lacks material("
    );
}

#[test]
fn spec_has_topics_for_expect_and_material() {
    for topic in ["expect", "material"] {
        let o = Command::new(env!("CARGO_BIN_EXE_cad"))
            .args(["spec", topic])
            .output()
            .expect("run cad");
        let out = String::from_utf8_lossy(&o.stdout);
        assert!(o.status.success(), "cad spec {topic} failed");
        assert!(
            out.contains(&format!("{topic}(")),
            "cad spec {topic} lacks `{topic}(`:\n{out}"
        );
    }
}
