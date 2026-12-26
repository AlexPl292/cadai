//! T277 acceptance checks through the CLI: the reproducer of
//! `crates/cad-lang/tests/near_coaxial_union.rs` (a profile arc coaxial with the boss only to
//! 1.39e-6) shows the nearly-coaxial warning in `cad eval`, and `cad export x.step` fails with
//! an error that names the same cause.

use std::path::Path;
use std::process::{Command, Output};

const REPRO: &str = "outline = polyline([[2.380952, 9.712418], \
    radius_arc([60.285714, 17.482353], 80), radius_arc([89.905470, 1.942232], -20), \
    radius_arc([100.614150, -30.920982], 80), radius_arc([83.842795, -41.784462], -10), \
    radius_arc([2.065017, -9.784462], 80), radius_arc([2.380952, 9.712418], -10, large=true)])\n\
    result = extrude(outline, 12) + cylinder(10, 20)\n";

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
fn the_reproducer_warns_at_eval_and_the_step_error_names_the_cause() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("near_coaxial_union_cli");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("r.cad");
    std::fs::write(&file, REPRO).unwrap();
    let f = file.to_str().unwrap();

    let o = cad(&["eval", f]);
    let out = text(&o);
    assert!(o.status.success(), "cad eval: {out}");
    // Column of `+`: awk '{print index($0, "+")}' on line 2 prints 31.
    assert!(
        out.lines().any(|l| l.starts_with("warning: line 2, col 31")
            && l.contains("coaxial")
            && l.contains("1.39e-6")),
        "{out}"
    );

    let step = dir.join("r.step");
    let o = cad(&["export", f, step.to_str().unwrap()]);
    let out = text(&o);
    assert!(
        !o.status.success(),
        "the STEP check of the reproducer fails: {out}"
    );
    assert!(
        out.contains("coaxial") && out.contains("1.39e-6") && out.contains("hull("),
        "{out}"
    );
}
