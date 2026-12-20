//! T163 acceptance check (language part): the 20 × 20 grid plate of
//! `pattern_single_boolean.rs` is at least 1.5× faster with one validity check per result.
//!
//! The limit is on the CPU time of this process, not wall time: other processes do not add
//! to it. This file holds one test, so no other test of this binary adds CPU time. Load
//! still raises the CPU time of the same work (efficiency cores, shared caches): at load
//! average 11–15 one run took up to 1.53 s. So the check takes the fastest of `RUNS` runs.
//!
//! Measured before T163 (this debug test, eval plus metrics of the grid plate): 2.15–2.19 s
//! CPU (2.60 s on a cold first run); wall time 2.07 s, of which ~0.84 s were four
//! `BRepCheck_Analyzer` runs on the same result. Limit 1.43 s = 2.15 / 1.5.
//!
//! Provenance of expected values: analytic, as in `pattern_single_boolean.rs`:
//! 220 × 220 × 5 with 400 holes r 2: V = 242000 − 400 · 20π; faces 6 planes + 400 cylinders.

use std::f64::consts::PI;

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const GRID_PLATE_CPU_LIMIT: f64 = 1.43;
const RUNS: usize = 3;

/// User plus system CPU time of this process, in seconds.
fn cpu_seconds() -> f64 {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    // SAFETY: `getrusage` fills `usage` and returns 0 on success.
    let usage = unsafe {
        assert_eq!(libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()), 0);
        usage.assume_init()
    };
    let secs = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 * 1e-6;
    secs(usage.ru_utime) + secs(usage.ru_stime)
}

#[test]
fn grid_plate_takes_at_most_its_cpu_limit() {
    let src = "plate = box(220, 220, 5)\n\
               hole = cylinder(2, 20, center=true).move(10, 10, 0)\n\
               result = plate - hole.pattern_linear(X, 20, 10).pattern_linear(Y, 20, 10)\n";
    let mut secs = f64::INFINITY;
    let mut m = None;
    for _ in 0..RUNS {
        let start = cpu_seconds();
        let model = match eval(&OcctKernel, src) {
            Ok(m) => m,
            Err(e) => panic!("expected success, got: {e}"),
        };
        m = Some(OcctKernel.metrics(model.result()).unwrap());
        secs = secs.min(cpu_seconds() - start);
    }
    let m = m.unwrap();
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert_eq!(m.faces, 406);
    assert_eq!(m.face_types.cylinder, 400);
    let want = 242000.0 - 400.0 * 20.0 * PI;
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume: got {}, expected {want}",
        m.volume
    );
    assert!(
        secs < GRID_PLATE_CPU_LIMIT,
        "the fastest of {RUNS} grid plates took {secs:.2} s of CPU time \
         (limit {GRID_PLATE_CPU_LIMIT} s)"
    );
}
