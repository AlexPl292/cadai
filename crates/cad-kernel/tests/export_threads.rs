//! T100 acceptance check: STEP export and import from many threads at once, from the
//! first call in the process on, never crash.
//!
//! The crash this guards against comes from OCCT's shared STEP translator state. It shows
//! in about 1 of 4 processes, so the test runs the stress in `CHILDREN` fresh child
//! processes (each a new first STEP call) and requires all of them to pass.
//!
//! Provenance: the volume is analytic (box 10 × 20 × 30 = 6000).

use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Barrier};

use cad_kernel::{Kernel, OcctKernel};

const K: OcctKernel = OcctKernel;
const THREADS: usize = 8;
const ROUNDS: usize = 20;
const CHILDREN: usize = 16;
/// Set in a child process: run the stress itself.
const CHILD_ENV: &str = "CADAI_T100_STRESS_CHILD";
const TEST_NAME: &str = "step_export_and_import_from_many_threads_at_once";

fn out_dir(child: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cadai-t100-{}-{child}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The stress: `THREADS` threads start together and each exports and re-imports a box
/// `ROUNDS` times.
fn stress(child: &str) {
    let dir = out_dir(child);
    let start = Arc::new(Barrier::new(THREADS));
    let handles: Vec<_> = (0..THREADS)
        .map(|t| {
            let dir = dir.clone();
            let start = Arc::clone(&start);
            std::thread::spawn(move || {
                let shape = K.make_box(10.0, 20.0, 30.0).unwrap();
                start.wait();
                for r in 0..ROUNDS {
                    let path = dir.join(format!("box-{t}-{r}.step"));
                    K.export_step(&shape, &path)
                        .unwrap_or_else(|e| panic!("thread {t} round {r}: export_step: {e}"));
                    let back = K
                        .import_step(&path)
                        .unwrap_or_else(|e| panic!("thread {t} round {r}: import_step: {e}"));
                    let m = K.metrics(&back).unwrap();
                    assert!(
                        m.valid,
                        "thread {t} round {r}: re-imported box must be valid"
                    );
                    // analytic: 10 * 20 * 30
                    assert!(
                        (m.volume - 6000.0).abs() < 1e-6,
                        "thread {t} round {r}: volume {} != 6000",
                        m.volume
                    );
                }
            })
        })
        .collect();
    let mut failures = Vec::new();
    for h in handles {
        if let Err(e) = h.join() {
            failures.push(
                e.downcast_ref::<String>()
                    .cloned()
                    .unwrap_or_else(|| "panic".into()),
            );
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    assert!(failures.is_empty(), "STEP calls failed: {failures:#?}");
}

#[test]
fn step_export_and_import_from_many_threads_at_once() {
    if let Ok(child) = std::env::var(CHILD_ENV) {
        stress(&child);
        return;
    }
    let exe = std::env::current_exe().unwrap();
    let children: Vec<_> = (0..CHILDREN)
        .map(|i| {
            Command::new(&exe)
                .args(["--exact", TEST_NAME, "--test-threads=1", "--nocapture"])
                .env(CHILD_ENV, i.to_string())
                .output()
                .unwrap()
        })
        .collect();
    let failed: Vec<String> = children
        .iter()
        .enumerate()
        .filter(|(_, o)| !o.status.success())
        .map(|(i, o)| {
            format!(
                "child {i}: {} — {}",
                o.status,
                String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .chain(String::from_utf8_lossy(&o.stderr).lines())
                    .filter(|l| l.contains("panicked") || l.contains("failed"))
                    .collect::<Vec<_>>()
                    .join(" | ")
            )
        })
        .collect();
    assert!(
        failed.is_empty(),
        "{} of {CHILDREN} processes crashed or failed in parallel STEP export/import:\n{}",
        failed.len(),
        failed.join("\n")
    );
}
