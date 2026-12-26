//! T275 acceptance checks through the CLI: reproducer A of
//! `crates/cad-lang/tests/unmeshable_boolean.rs` (an arm whose R20 arc follows the boss
//! circle only to ~5e-7, joined with the boss) shows the boolean retry warning with the
//! triangulation reason in `cad eval`, and exports to PNG, STL and STEP.

use std::path::Path;
use std::process::{Command, Output};

const A: &str = "outline = polyline([[0, 17.482353], [60.285714, 17.482353], \
    radius_arc([89.905470, 1.942232], -20), [89.905470, -30], [0, -30], [0, 17.482353]])\n\
    result = extrude(outline, 12) + cylinder(20, 20).move(70, 0, 0)\n";

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

fn text(o: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn a_evaluates_with_the_warning_and_exports() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("unmeshable_boolean_cli");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("a.cad");
    std::fs::write(&file, A).unwrap();
    let f = file.to_str().unwrap();

    let o = cad(&["eval", f]);
    let out = text(&o);
    assert!(o.status.success(), "cad eval: {out}");
    assert!(out.contains("valid, 1 solid"), "{out}");
    assert!(
        out.lines().any(|l| l.starts_with("warning: line 2")
            && l.contains("needed a retry")
            && l.contains("could not be triangulated")),
        "{out}"
    );

    for (name, extra) in [
        ("a.png", &["--view", "iso"][..]),
        ("a.stl", &[][..]),
        ("a.step", &[][..]),
    ] {
        let target = dir.join(name);
        let mut args = vec!["export", f, target.to_str().unwrap()];
        args.extend_from_slice(extra);
        let o = cad(&args);
        assert!(o.status.success(), "cad export {name}: {}", text(&o));
        assert!(target.is_file(), "{name} not written");
    }
}
