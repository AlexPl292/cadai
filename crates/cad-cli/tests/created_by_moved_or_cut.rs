//! T215: the language reference on `created_by` of a statement that moves, groups or cuts,
//! and the output of `cad` for a model with such statements.
//!
//! Provenance of expected values: the acceptance criteria of T215. Counts are analytic: a
//! plate with two through holes has 6 plane faces and 2 cylinder walls.

use std::path::Path;
use std::process::Command;

fn cad(args: &[&str]) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad");
    assert!(
        o.status.success(),
        "cad {args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn spec_entry_of_created_by_names_moved_grouped_and_cut_shapes() {
    let out = cad(&["spec", "selectors"]);
    let (_, entry) = out.split_once("created_by=").expect("the `created_by` key");
    let (entry, _) = entry.split_once("radius").expect("the next key");
    for word in ["move", "group", "cut"] {
        assert!(entry.contains(word), "`{word}` in: {entry}");
    }
}

#[test]
fn output_names_only_the_primitives() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("created_by_moved_or_cut");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("model.cad");
    std::fs::write(
        &file,
        "p = box(40, 40, 10)
h = cylinder(3, 30).move(10, 10, -5)
hs = group([h, h.move(20, 20, 0)])
result = p - hs
",
    )
    .unwrap();
    let file = file.to_str().unwrap();

    let out = cad(&["inspect", file, "--select", "faces(created_by=hs)"]);
    let walls: Vec<&str> = out.lines().filter(|l| l.contains(" tags=")).collect();
    assert_eq!(walls.len(), 2, "{out}");
    assert!(walls.iter().all(|l| l.contains(" tags=h ")), "{out}");

    let out = cad(&["inspect", file]);
    let mut tags: Vec<&str> = out
        .lines()
        .filter_map(|l| l.split_once(" tags=")?.1.split(' ').next())
        .collect();
    tags.sort_unstable();
    tags.dedup();
    assert_eq!(tags, ["h", "h,p", "p"], "{out}");

    let out = cad(&["eval", file]);
    assert!(out.lines().any(|l| l == "features: p 6, h 2"), "{out}");
}
