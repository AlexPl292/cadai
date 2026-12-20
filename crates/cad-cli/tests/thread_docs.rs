//! T141: the language reference documents `helix(...)`, `thread(...)` and `threaded_rod(...)`
//! with the ISO metric presets and the cosmetic mode.
//!
//! Provenance of expected values: the acceptance criteria of T141 (ISO metric coarse/fine
//! presets M2–M24, `external=`, `modeled=false`).

use std::process::Command;

fn spec(topic: &str) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("spec")
        .args(topic.split(' '))
        .output()
        .expect("run cad");
    assert!(o.status.success(), "cad spec {topic} failed");
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn spec_documents_threads() {
    // T173: one function prints only its own entry; both thread entries together.
    for topic in ["thread threaded_rod", "threaded_rod thread", "threads"] {
        let out = spec(topic);
        for word in [
            "thread(",
            "threaded_rod(",
            "M2",
            "M24",
            "M8x1",
            "external=false",
            "modeled=false",
        ] {
            assert!(
                out.contains(word),
                "cad spec {topic} lacks `{word}`:\n{out}"
            );
        }
    }
}

#[test]
fn spec_documents_the_helix_path() {
    let out = spec("helix");
    for word in ["helix(", "lefthand", "sweep("] {
        assert!(out.contains(word), "cad spec helix lacks `{word}`:\n{out}");
    }
}
