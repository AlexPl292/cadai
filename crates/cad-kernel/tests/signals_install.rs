//! Installation of the signal handlers, in its own test binary: no other test may
//! install them first.

use cad_kernel::{testing, Kernel, OcctKernel};

/// POSIX signal numbers, the same on Linux and macOS.
const NON_FAULT_SIGNALS: [(i32, &str); 6] = [
    (1, "SIGHUP"),
    (2, "SIGINT"),
    (3, "SIGQUIT"),
    (13, "SIGPIPE"),
    (14, "SIGALRM"),
    (15, "SIGTERM"),
];

extern "C" {
    /// libc `signal`: installs `handler`, returns the previous one (0 = SIG_DFL).
    fn signal(sig: i32, handler: usize) -> usize;
}

/// SIG_IGN on Linux and macOS.
const SIG_IGN: usize = 1;

/// Current handler of `sig`. Swaps in SIG_IGN for a moment and puts the old one back;
/// safe here because this binary has one test and no thread raises these signals.
fn handler(sig: i32) -> usize {
    // SAFETY: plain libc call; the previous handler is restored at once.
    unsafe {
        let old = signal(sig, SIG_IGN);
        signal(sig, old);
        old
    }
}

#[test]
fn first_kernel_call_installs_fault_handlers_and_keeps_other_signals() {
    assert!(
        !testing::signal_handlers_installed(),
        "no kernel call ran yet, the handlers must not be installed"
    );
    let before: Vec<usize> = NON_FAULT_SIGNALS.iter().map(|(s, _)| handler(*s)).collect();

    OcctKernel
        .make_box(1.0, 1.0, 1.0)
        .expect("make_box(1, 1, 1)");

    assert!(
        testing::signal_handlers_installed(),
        "the first kernel call must install OSD::SetSignal"
    );
    for ((sig, name), old) in NON_FAULT_SIGNALS.iter().zip(before) {
        assert_eq!(
            handler(*sig),
            old,
            "{name} disposition changed: Ctrl-C and kill must keep working"
        );
    }
}
