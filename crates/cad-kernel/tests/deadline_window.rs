//! T225 acceptance checks: a stop attempt that reaches the thread outside the catch scope of
//! its deadline guard does not leave the guard before the watchdog has ended.
//!
//! The watchdog uses the stack frame of the guard. If a jump leaves the guard first, the
//! watchdog runs on with a dead frame and the process crashes. `testing::inject_stop_at`
//! holds the thread in one window of the guard until a stop attempt is there, so the order
//! of events is the same on an idle and on a loaded machine.
//!
//! Each case is a child process (this test binary, ignored test `window_child`), because the
//! defect ends the process.

use std::process::{Command, Stdio};
use std::time::Duration;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{StopWindow, HANG_GUARD};
use cad_kernel::{testing, Kernel, OcctKernel};

const K: OcctKernel = OcctKernel;

/// Names the window for the child process.
const WINDOW_VAR: &str = "CADAI_TEST_STOP_WINDOW";

const WINDOWS: [StopWindow; 3] = [
    StopWindow::BeforeStart,
    StopWindow::AfterStop,
    StopWindow::AfterFailure,
];

#[test]
#[ignore = "run in a child process by the checks of this file"]
fn window_child() {
    let name = std::env::var(WINDOW_VAR).expect("the parent names the window");
    let window = WINDOWS
        .into_iter()
        .find(|w| format!("{w:?}") == name)
        .expect("a known window");
    let stopped = std::thread::spawn(move || {
        let cube = K.make_box(10.0, 10.0, 10.0).unwrap();
        let rod = K.make_cylinder(2.0, 20.0).unwrap();
        let _scope = Scope::start(Duration::from_millis(100));
        testing::inject_stop_at("union", window);
        K.union(&cube, &rod).map(|_| ())
    })
    .join()
    .expect("the stopped thread must not panic");

    // The stack of the stopped thread is gone. A watchdog that still runs uses it and
    // crashes this process; the wait gives it the time to do so.
    if testing::live_watchdogs() != 0 {
        eprintln!("LIVE WATCHDOG: the guard returned {stopped:?} before its watchdog ended");
        std::thread::sleep(HANG_GUARD);
        panic!("the watchdog outlives its guard");
    }
    let e = stopped.expect_err("the union must stop with an error");
    assert!(e.is_deadline(), "not a deadline error: {e}");

    // The next window on the same thread stops too, and without a window the union runs.
    let cube = K.make_box(10.0, 10.0, 10.0).unwrap();
    let rod = K.make_cylinder(2.0, 20.0).unwrap();
    for _ in 0..2 {
        let _scope = Scope::start(Duration::from_millis(100));
        testing::inject_stop_at("union", window);
        let e = K.union(&cube, &rod).map(|_| ()).expect_err("must stop");
        assert!(e.is_deadline(), "not a deadline error: {e}");
        assert_eq!(testing::live_watchdogs(), 0);
    }
    K.union(&cube, &rod).expect("a union without a window");
}

fn check(window: StopWindow) {
    let out = Command::new(std::env::current_exe().unwrap())
        .args(["window_child", "--exact", "--ignored", "--nocapture"])
        .env(WINDOW_VAR, format!("{window:?}"))
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .output()
        .expect("run the child");
    assert!(
        out.status.success(),
        "a stop attempt in the window {window:?} ended the process ({}):\n{}",
        out.status,
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_stop_before_the_operation_starts_is_an_error() {
    check(StopWindow::BeforeStart);
}

#[test]
fn a_second_stop_right_after_the_first_is_an_error() {
    check(StopWindow::AfterStop);
}

#[test]
fn a_stop_right_after_the_operation_failed_is_an_error() {
    check(StopWindow::AfterFailure);
}
