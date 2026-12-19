//! T138: `--timeout <seconds>` sets the time window of a `cad` command.
//!
//! The model's first long kernel operation is the difference on line 3; a window of 1 µs
//! is spent by then, so that operation is stopped at once.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PLATE: &str = "plate = box(40, 20, 5)\n\
                     hole = cylinder(3, 5).move(20, 10, 0)\n\
                     result = plate - hole\n";

fn model(test: &str) -> (PathBuf, PathBuf) {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("timeout")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join("plate.cad");
    std::fs::write(&p, PLATE).unwrap();
    (d, p)
}

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

fn text(o: &Output) -> String {
    format!(
        "exit {:?}\nstdout:\n{}\nstderr:\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[test]
fn a_spent_window_stops_eval_with_the_operation_and_its_line() {
    let (_d, p) = model("eval");
    let o = cad(&["eval", "--timeout", "0.000001", p.to_str().unwrap()]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    for w in ["line 3", "`difference`", "did not finish", "--timeout"] {
        assert!(t.contains(w), "must contain `{w}`: {t}");
    }
}

#[test]
fn the_flag_works_after_the_arguments_of_export() {
    let (d, p) = model("export");
    let out = d.join("plate.step");
    let o = cad(&[
        "export",
        p.to_str().unwrap(),
        out.to_str().unwrap(),
        "--timeout",
        "0.000001",
    ]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    assert!(t.contains("did not finish"), "{t}");
    assert!(!out.exists(), "no file after a stopped eval");
}

#[test]
fn a_generous_window_changes_nothing() {
    let (_d, p) = model("generous");
    let o = cad(&["eval", "--timeout", "30", p.to_str().unwrap()]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(t.contains("volume"), "{t}");
}

#[test]
fn a_bad_timeout_is_a_usage_error() {
    let (_d, p) = model("bad");
    for bad in ["0", "-2", "ten", "inf"] {
        let o = cad(&["eval", "--timeout", bad, p.to_str().unwrap()]);
        let t = text(&o);
        assert_eq!(o.status.code(), Some(2), "--timeout {bad}: {t}");
        assert!(t.contains("--timeout"), "{t}");
    }
    let o = cad(&["eval", p.to_str().unwrap(), "--timeout"]);
    assert_eq!(o.status.code(), Some(2), "missing value: {}", text(&o));
}
