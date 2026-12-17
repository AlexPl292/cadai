//! Hardware signals inside OCCT calls become `Err`; the process keeps running.
//! Own test binary: a regression here kills only this binary, not the other suites.

use cad_kernel::{testing, Kernel, OcctKernel};

#[test]
fn signal_handlers_are_installed_by_the_first_kernel_call() {
    let k = OcctKernel;
    k.make_box(1.0, 1.0, 1.0).expect("make_box(1, 1, 1)");
    assert!(
        testing::signal_handlers_installed(),
        "OSD::SetSignal must be installed before the first kernel call returns"
    );
}

#[test]
fn null_handle_deref_becomes_err_naming_the_signal() {
    let err = match testing::null_handle_deref() {
        Ok(()) => panic!("a null handle dereference must be an error"),
        Err(e) => e,
    };
    let text = err.to_string();
    // A null load is SIGSEGV on Linux; macOS may report SIGBUS for some addresses.
    assert!(
        text.contains("SIGSEGV") || text.contains("SIGBUS"),
        "error must name the signal, got: {text}"
    );
    // The process keeps running: a later kernel call still works.
    // Provenance: analytic, V = 2 * 3 * 4.
    let v = OcctKernel
        .volume(&OcctKernel.make_box(2.0, 3.0, 4.0).expect("make_box"))
        .expect("volume");
    assert!((v - 24.0).abs() <= 1e-9, "volume {v}, expected 24");
}

#[test]
fn signals_in_parallel_threads_stay_in_their_thread() {
    let handles: Vec<_> = (0..8)
        .map(|i| {
            std::thread::spawn(move || {
                for _ in 0..20 {
                    if i % 2 == 0 {
                        assert!(testing::null_handle_deref().is_err());
                    } else {
                        // Provenance: analytic, V = 1 * 2 * 3.
                        let k = OcctKernel;
                        let b = k.make_box(1.0, 2.0, 3.0).expect("make_box");
                        let v = k.volume(&b).expect("volume");
                        assert!((v - 6.0).abs() <= 1e-9, "volume {v}, expected 6");
                    }
                }
            })
        })
        .collect();
    for h in handles {
        h.join().expect("thread must not panic");
    }
}
