//! T210 acceptance check: no check compares a measured time with a fixed limit, so the gate
//! gives the same result on a loaded machine. A check of speed counts work
//! (`testing::boolean_runs`, `integration_rules`, `long_calls`, `refused_stops`,
//! `analyzer_runs`); a check of a hang waits with the shared `testing::HANG_GUARD`.
//!
//! The check reads the sources of all tests: a clock may appear only in `CLOCKS`, and a wait
//! with a timeout must use the guard. The list of the checks is in `docs/development.md`
//! (Checks and time).

use std::path::{Path, PathBuf};

/// The files that may read a clock, how often, and why load cannot change their outcome.
const CLOCKS: &[(&str, usize, &str)] = &[
    (
        "crates/cad-kernel/tests/deadline.rs",
        2,
        "a lower bound: the loft is not stopped before its limit; load only adds time",
    ),
    (
        "crates/cad-cli/tests/timeout.rs",
        2,
        "a calibration: the window is a multiple of a run timed right before",
    ),
    (
        "crates/cad-lang/tests/deadline_eval.rs",
        2,
        "a calibration: the window is at least a multiple of a run timed right before",
    ),
];

const CLOCK_READS: &[&str] = &[
    "Instant::now",
    ".elapsed()",
    "SystemTime::now",
    "clock_gettime",
    "getrusage",
    "time.monotonic",
    "time.perf_counter",
    "time.process_time",
    "time.time(",
];

/// The calls that wait with a time limit: file extension, call, and the argument it must have.
const WAITS: &[(&str, &str, &str)] = &[
    ("rs", "recv_timeout(", "HANG_GUARD)"),
    ("rs", "wait_timeout(", "HANG_GUARD)"),
    ("rs", "set_read_timeout(", "Some(HANG_GUARD))"),
    ("rs", "set_write_timeout(", "Some(HANG_GUARD))"),
    ("py", "timeout=", "HANG_GUARD"),
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = std::fs::read_dir(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs" || e == "py") {
            out.push(path);
        }
    }
}

#[test]
fn no_check_compares_a_measured_time_with_a_fixed_limit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in [
        "crates/cad-cli/tests",
        "crates/cad-core/tests",
        "crates/cad-kernel/tests",
        "crates/cad-lang/tests",
        "evals/tests",
        "oracle/tests",
    ] {
        let dir = root.join(dir);
        if dir.is_dir() {
            sources(&dir, &mut files);
        }
    }
    assert!(files.len() > 100, "only {} test sources", files.len());

    let mut wrong = Vec::new();
    for path in files {
        let name = path.strip_prefix(&root).unwrap().to_str().unwrap();
        if name == "crates/cad-kernel/tests/checks_without_clocks.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let mut reads = Vec::new();
        for (i, line) in text.lines().enumerate() {
            let code = line.trim_start();
            if code.starts_with("//") || code.starts_with('#') {
                continue;
            }
            if CLOCK_READS.iter().any(|c| code.contains(c)) {
                reads.push(format!("{name}:{}: reads a clock: {code}", i + 1));
            }
            for (extension, wait, guard) in WAITS {
                if !name.ends_with(extension) {
                    continue;
                }
                if let Some((_, arg)) = code.split_once(wait) {
                    if !arg.starts_with(guard) {
                        wrong.push(format!(
                            "{name}:{}: waits without HANG_GUARD: {code}",
                            i + 1
                        ));
                    }
                }
            }
        }
        let allowed = CLOCKS
            .iter()
            .find(|(file, _, _)| *file == name)
            .map_or(0, |(_, n, _)| *n);
        if reads.len() != allowed {
            wrong.extend(reads);
        }
    }
    assert!(
        wrong.is_empty(),
        "a time limit in a check depends on the machine's load; count work instead \
         (cad_kernel::testing), or wait with HANG_GUARD:\n{}",
        wrong.join("\n")
    );
}
