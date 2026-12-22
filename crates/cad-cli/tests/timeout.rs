//! T138: `--timeout <seconds>` sets the time window of a `cad` command.
//!
//! The model's first long kernel operation is the difference on line 3; a window of 1 µs
//! is spent by then, so that operation is stopped at once.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use cad_kernel::testing::HANG_GUARD;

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
    let o = cad(&["eval", "--timeout", "3600", p.to_str().unwrap()]);
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(t.contains("volume"), "{t}");
}

/// T194: a draft that loops in OCCT (T110 reproducer, `crates/cad-lang/tests/draft_hang.rs`:
/// the crescent prism) is stopped inside real kernel code. The stop must not leave the process
/// unable to exit: every run ends with the error code 1. The loop takes minutes (9.5 min at
/// 3°, T110), longer than the hang guard, and the switch lifts the draft's own limit, so only
/// the window ends a run. The windows vary so the stop lands at different points of the loop.
///
/// Which angle loops depends on the CPU architecture (T233): 3.1° loops on arm64 and takes
/// 0.24 s on x86_64, where 3.2° runs for more than 60 s. The program drafts both, 3.1° first,
/// so one of them loops on each.
///
/// The draft must start inside the window. So each window is 4 × the time that `cad eval` of
/// the line before the drafts takes right then: load scales both (T210).
#[test]
fn a_stopped_kernel_loop_exits_with_its_error_every_time() {
    const TOOL: &str = "tool = extrude(circle(10) - circle(8, at=[12, 0]), 40)\n";
    const DRAFT: &str = "d31 = tool.draft(tool.faces(type=\"cylinder\"), 3.1, XY)\n\
                         result = tool.draft(tool.faces(type=\"cylinder\"), 3.2, XY)\n";
    const POLL: Duration = Duration::from_millis(20);
    let (d, _) = model("stopped_loop");
    let p = d.join("draft.cad");
    std::fs::write(&p, format!("{TOOL}{DRAFT}")).unwrap();
    let tool = d.join("tool.cad");
    std::fs::write(&tool, TOOL).unwrap();
    for i in 0..25 {
        let start = Instant::now();
        let o = cad(&["eval", tool.to_str().unwrap()]);
        let calibration = start.elapsed().as_secs_f64();
        assert_eq!(o.status.code(), Some(0), "{}", text(&o));
        let window = 4.0 * calibration + 0.02 * f64::from(i);
        let mut child = Command::new(env!("CARGO_BIN_EXE_cad"))
            .env("CADAI_LIFT_TIME_LIMITS", "1")
            .args([
                "eval",
                "--timeout",
                &window.to_string(),
                p.to_str().unwrap(),
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("run cad");
        let mut status = None;
        for _ in 0..HANG_GUARD.as_millis() / POLL.as_millis() {
            status = child.try_wait().unwrap();
            if status.is_some() {
                break;
            }
            std::thread::sleep(POLL);
        }
        let Some(status) = status else {
            let _ = child.kill();
            let _ = child.wait();
            panic!("run {i} (--timeout {window}) did not exit");
        };
        let mut err = String::new();
        child
            .stderr
            .take()
            .unwrap()
            .read_to_string(&mut err)
            .unwrap();
        assert_eq!(
            status.code(),
            Some(1),
            "run {i} (--timeout {window}): {err}"
        );
        assert!(err.contains("`draft`"), "run {i}: {err}");
        assert!(err.contains("did not finish"), "run {i}: {err}");
    }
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
