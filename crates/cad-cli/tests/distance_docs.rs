//! T149: the language reference documents `distance(...)` and the number form of `expect`, and
//! the drawing skill shows a dimension check.
//!
//! Provenance of expected values: the acceptance criteria of T149 (a number function
//! `distance(a, b)`, `expect(value, expected, tol=...)` on a number).

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn spec(topic: &str) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(["spec", topic])
        .output()
        .expect("run cad");
    assert!(o.status.success(), "cad spec {topic} failed");
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn spec_documents_distance() {
    let out = spec("distance");
    assert!(
        out.contains("distance("),
        "cad spec distance lacks `distance(`:\n{out}"
    );
}

#[test]
fn spec_documents_expect_on_a_number() {
    let out = spec("expect");
    assert!(
        out.contains("expect(distance("),
        "cad spec expect lacks the number form `expect(distance(...), ...)`:\n{out}"
    );
}

#[test]
fn drawing_skill_shows_a_dimension_check() {
    let s = std::fs::read_to_string(root().join("skills/cadai-from-drawing/SKILL.md"))
        .expect("read skill");
    assert!(
        s.contains("expect(distance("),
        "cadai-from-drawing lacks `expect(distance(`"
    );
}
