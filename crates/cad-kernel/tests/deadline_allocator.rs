//! T240 acceptance check: a deadline stop never jumps out of code that the allocator called.
//!
//! The allocator holds its lock while it calls the system (`mmap`, `madvise`, ...). A jump
//! from there leaves the lock held by the stopped thread. On macOS the next allocation on
//! that thread finds its own lock and traps (`__builtin_trap`: SIGILL on x86_64), which
//! OCCT's signal handler reports as "*** Abort *** an exception was raised, but no catch was
//! found" (issue #240). The watchdog sees the return address of the interrupted function
//! only on arm64, so on x86_64 every such stop was allowed.
//!
//! The check puts the allocator two frames above the interrupted code: a test malloc zone
//! whose `malloc` calls a function that waits (`testing::inject_allocator_wait`). The stop
//! must wait until the allocator returned.

#![cfg(target_os = "macos")]

use std::sync::mpsc;
use std::time::Duration;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{self, HANG_GUARD};
use cad_kernel::{Kernel, OcctKernel};

const K: OcctKernel = OcctKernel;

/// Window of the stopped call.
const WINDOW: Duration = Duration::from_millis(10);

#[test]
fn a_stop_waits_until_the_allocator_returned() {
    for i in 0..5 {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let cube = K.make_box(10.0, 10.0, 10.0).unwrap();
            let rod = K.make_cylinder(2.0, 20.0).unwrap();
            let _scope = Scope::start(WINDOW);
            testing::inject_allocator_wait("union");
            let out = K.union(&cube, &rod).map(|_| ());
            let _ = tx.send((out, testing::stopped_in_allocator()));
        });
        let (out, in_allocator) = rx
            .recv_timeout(HANG_GUARD)
            .unwrap_or_else(|_| panic!("stop {i} did not return"));
        let e = out.expect_err("the waiting union must stop with an error");
        assert!(e.is_deadline(), "stop {i}: not a deadline error: {e}");
        assert!(
            !in_allocator,
            "stop {i} jumped out of code that the allocator called"
        );
    }
}
