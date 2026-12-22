//! T194 acceptance check: a deadline stop never leaves OCCT's error-handler lock held.
//!
//! Every OCCT error-handler scope (`OCC_CATCH_SIGNALS`) takes one process-wide lock in its
//! constructor and destructor. The deadline stop jumps out of the running kernel code; a
//! jump while that thread holds the lock leaves it held, and the next scope on any other
//! thread then waits forever.
//!
//! The stress run stops many calls that enter and leave such scopes in a tight loop
//! (`testing::inject_scope_loop`). After each stop a new thread runs a guarded kernel call
//! (a box: one scope) and must return: a wait for the held lock never ends.
//!
//! The stress run is a child process (this test binary, ignored test `stress_child`): a
//! held lock also blocks the exit of the process, so the parent kills a child that does not
//! end. A child that finds the lock held aborts: its normal exit would wait for the lock
//! too.

use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{testing, Kernel, OcctKernel};

const K: OcctKernel = OcctKernel;

/// Stops in one stress run.
const STOPS: usize = 500;

/// Refused stop attempts that one stress run may need: one per stop. Measured: 15 (scope
/// loop) and 18 (throw loop). A watchdog that also refuses the dynamic loader's code needs
/// thousands for one stop of the throw loop (T194: 7311 attempts, 99.8 % refused).
const REFUSED: u64 = STOPS as u64;

/// Window of each stopped call.
const WINDOW: Duration = Duration::from_millis(10);

/// The exit status of a stress child, or `None` when it did not end and was killed. The
/// guard is for the `STOPS` stops together (about 30 s on an idle machine): the child itself
/// guards each call with `HANG_GUARD`.
fn exit_of(child: &mut Child) -> Option<ExitStatus> {
    const POLL: Duration = Duration::from_millis(50);
    let polls = (6 * HANG_GUARD).as_millis() / POLL.as_millis();
    for _ in 0..polls {
        if let Some(s) = child.try_wait().unwrap() {
            return Some(s);
        }
        std::thread::sleep(POLL);
    }
    let _ = child.kill();
    let _ = child.wait();
    None
}

#[test]
#[ignore = "run by stops_never_leave_the_error_handler_lock_held in a child process"]
fn stress_child() {
    for i in 0..STOPS {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let cube = K.make_box(10.0, 10.0, 10.0).unwrap();
            let rod = K.make_cylinder(2.0, 20.0).unwrap();
            let _scope = Scope::start(WINDOW);
            testing::inject_scope_loop("union");
            let _ = tx.send(K.union(&cube, &rod).map(|_| ()));
        });
        let Ok(stopped) = rx.recv_timeout(HANG_GUARD) else {
            eprintln!("HELD LOCK: stop {i} did not return in {HANG_GUARD:?}");
            std::process::abort();
        };
        let e = stopped.expect_err("the looping union must stop with an error");
        assert!(e.is_deadline(), "stop {i}: not a deadline error: {e}");

        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(K.make_box(1.0, 2.0, 3.0).map(|_| ()));
        });
        match rx.recv_timeout(HANG_GUARD) {
            Ok(r) => r.unwrap_or_else(|e| panic!("stop {i}: the box failed: {e}")),
            Err(_) => {
                eprintln!(
                    "HELD LOCK: a guarded call after stop {i} did not return in {HANG_GUARD:?}"
                );
                std::process::abort();
            }
        }
        assert_stops_soon();
    }
}

/// The stops of a stress run so far did not wait long for a safe point. The refused attempts
/// are counted, not timed: they depend on the code the thread runs, not on the machine's
/// load (T210).
fn assert_stops_soon() {
    let refused = testing::refused_stops();
    assert!(
        refused <= REFUSED,
        "{refused} refused attempts for {STOPS} stops, limit {REFUSED}"
    );
}

#[test]
fn stops_never_leave_the_error_handler_lock_held() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["stress_child", "--exact", "--ignored", "--nocapture"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run the stress child");
    let status = exit_of(&mut child);
    let mut err = String::new();
    if let Some(mut e) = child.stderr.take() {
        use std::io::Read;
        let _ = e.read_to_string(&mut err);
    }
    match status {
        None => panic!("the stress run did not end (a held lock blocks the exit):\n{err}"),
        Some(s) => assert!(s.success(), "the stress run failed ({s}):\n{err}"),
    }
}

/// T194 review check: a stop must not land in the C++ unwinder either, whose lock every
/// later exception needs. The stopped call throws and catches an OCCT exception in a tight
/// loop (`testing::inject_throw_loop`); after each stop a new thread runs a guarded call
/// that throws inside OCCT (`BRepPrimAPI_MakeBox` with a zero side raises
/// `Standard_DomainError`) and must return.
#[test]
#[ignore = "run by stops_never_leave_the_unwinder_lock_held in a child process"]
fn throw_stress_child() {
    for i in 0..STOPS {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let cube = K.make_box(10.0, 10.0, 10.0).unwrap();
            let rod = K.make_cylinder(2.0, 20.0).unwrap();
            let _scope = Scope::start(WINDOW);
            testing::inject_throw_loop("union");
            let _ = tx.send(K.union(&cube, &rod).map(|_| ()));
        });
        let Ok(stopped) = rx.recv_timeout(HANG_GUARD) else {
            eprintln!("HELD LOCK: stop {i} did not return in {HANG_GUARD:?}");
            std::process::abort();
        };
        let e = stopped.expect_err("the looping union must stop with an error");
        assert!(e.is_deadline(), "stop {i}: not a deadline error: {e}");

        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(K.make_box(0.0, 2.0, 3.0).map(|_| ()));
        });
        if rx.recv_timeout(HANG_GUARD).is_err() {
            eprintln!("HELD LOCK: a throwing call after stop {i} did not return in {HANG_GUARD:?}");
            std::process::abort();
        }
        assert_stops_soon();
    }
}

#[test]
fn stops_never_leave_the_unwinder_lock_held() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["throw_stress_child", "--exact", "--ignored", "--nocapture"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run the throw stress child");
    let status = exit_of(&mut child);
    let mut err = String::new();
    if let Some(mut e) = child.stderr.take() {
        use std::io::Read;
        let _ = e.read_to_string(&mut err);
    }
    match status {
        None => panic!("the throw stress run did not end:\n{err}"),
        Some(s) => assert!(s.success(), "the throw stress run failed ({s}):\n{err}"),
    }
}
