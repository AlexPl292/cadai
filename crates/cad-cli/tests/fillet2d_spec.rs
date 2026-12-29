//! T298: `cad spec fillet2d` says which coordinates `at=` takes: those of the plane the profile
//! was drawn on, which an in-plane `move`/`rotate` does not change.
//!
//! Provenance: the acceptance criteria of T298.

use std::process::Command;

#[test]
fn spec_says_which_coordinates_at_takes() {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(["spec", "fillet2d"])
        .output()
        .expect("run cad");
    assert!(o.status.success());
    let text = String::from_utf8_lossy(&o.stdout).replace('\n', " ");
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(text.contains("drawn on"), "{text}");
    assert!(text.contains("move"), "{text}");
    assert!(text.contains("rotate"), "{text}");
}
