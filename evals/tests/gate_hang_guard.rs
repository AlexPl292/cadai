//! T251 acceptance checks: `scripts/test-hang-guard.sh` ends a test run red when one test
//! binary runs longer than the hang limit, and names the binary and its unfinished tests.
//! The gate runs `cargo test` through it.
//!
//! A fake `cargo test` (a shell script) prints cargo's `Running` line and starts a fake test
//! binary that never ends. The checks set the limit to 1 s (`CADAI_TEST_HANG_LIMIT`), so they
//! do not wait the default limit, and wait for the guard with `HANG_GUARD`.
//!
//! T261: the checks do not depend on how fast the fake binary prints. The fake binary calls
//! `ready` (it creates the file in `CADAI_TEST_HANG_START_FILE`) once its result lines are
//! written, and the guard's limit counts only from then.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use cad_kernel::testing::HANG_GUARD;

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn script(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// A temp dir with `cargo` (fake `cargo test`) and `fake-0123` (fake test binary).
/// `body` is the part of the fake binary that runs the tests; it calls `ready` once its result
/// lines are written (the guard's limit starts then).
fn fixture(name: &str, body: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("cadai-hang-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let bin = root.join("fake-0123");
    script(
        &bin,
        &format!(
            "#!/bin/sh\n\
             ready() {{ : >'{}'; }}\n\
             if [ \"$1\" = --list ]; then\n\
             echo 'fast_one: test'\n\
             echo 'slow_one: test'\n\
             echo 'slow_two: test'\n\
             exit 0\n\
             fi\n\
             echo\n\
             echo 'running 3 tests'\n\
             {body}\n",
            start_file(&root).display()
        ),
    );
    script(
        &root.join("cargo"),
        &format!(
            "#!/bin/sh\n\
             echo '    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.1s'\n\
             if [ \"$CARGO_TERM_COLOR\" = always ]; then\n\
             printf '\\033[1m\\033[92m     Running\\033[0m tests/fake.rs ({})\\n'\n\
             else\n\
             echo '     Running tests/fake.rs ({})'\n\
             fi\n\
             exec '{}'\n",
            bin.display(),
            bin.display(),
            bin.display()
        ),
    );
    root
}

/// The file the fake binary's `ready` creates.
fn start_file(root: &Path) -> PathBuf {
    root.join("started")
}

fn guard(root: &Path, limit: &str) -> Output {
    guard_env(root, limit, &[])
}

fn guard_env(root: &Path, limit: &str, envs: &[(&str, &str)]) -> Output {
    let (tx, rx) = std::sync::mpsc::channel();
    let cargo = root.join("cargo");
    let start = start_file(root);
    let limit = limit.to_string();
    let envs: Vec<(String, String)> = envs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    std::thread::spawn(move || {
        let out = Command::new(repo().join("scripts/test-hang-guard.sh"))
            .arg(cargo)
            .arg("test")
            .env("CADAI_TEST_HANG_LIMIT", limit)
            .env("CADAI_TEST_HANG_START_FILE", start)
            .envs(envs)
            .output()
            .expect("run scripts/test-hang-guard.sh");
        let _ = tx.send(out);
    });
    rx.recv_timeout(HANG_GUARD)
        .expect("the guard ends a hanging test binary")
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn a_hanging_test_binary_ends_red_with_its_name_and_unfinished_tests() {
    let sleep = (2 * HANG_GUARD).as_secs();
    let root = fixture(
        "hang",
        &format!("echo 'test fast_one ... ok'\nready\nsleep {sleep}"),
    );
    let out = guard(&root, "1");
    let all = text(&out);
    assert!(!out.status.success(), "{all}");
    // The test output reaches the caller.
    assert!(all.contains("test fast_one ... ok"), "{all}");
    let bin = root.join("fake-0123");
    assert!(
        all.lines()
            .any(|l| l.starts_with("== hang: test binary tests/fake.rs")
                && l.contains(&bin.display().to_string())
                && l.contains("CADAI_TEST_HANG_LIMIT")),
        "{all}"
    );
    assert!(
        all.lines()
            .any(|l| l == "== unfinished tests: slow_one slow_two"),
        "{all}"
    );
    // The hanging binary is killed, not left running.
    let ps = Command::new("pgrep")
        .arg("-f")
        .arg(bin.display().to_string())
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&ps.stdout).trim().is_empty(),
        "still running: {}",
        String::from_utf8_lossy(&ps.stdout)
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_run_that_ends_keeps_its_output_and_exit_status() {
    let root = fixture("pass", "echo 'test fast_one ... ok'\nexit 0");
    let out = guard(&root, "1200");
    let all = text(&out);
    assert!(out.status.success(), "{all}");
    assert!(all.contains("test fast_one ... ok"), "{all}");
    assert!(!all.contains("== hang"), "{all}");
    fs::remove_dir_all(root).unwrap();

    let root = fixture("fail", "echo 'test fast_one ... FAILED'\nexit 101");
    let out = guard(&root, "1200");
    let all = text(&out);
    assert_eq!(out.status.code(), Some(101), "{all}");
    assert!(all.contains("test fast_one ... FAILED"), "{all}");
    assert!(!all.contains("== hang"), "{all}");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_gate_runs_cargo_test_through_the_guard_with_a_20_minute_default() {
    let gate = fs::read_to_string(repo().join("scripts/gate.sh")).unwrap();
    assert!(
        gate.lines()
            .any(|l| l.trim() == "scripts/test-hang-guard.sh cargo test --workspace"),
        "scripts/gate.sh must run cargo test through scripts/test-hang-guard.sh:\n{gate}"
    );
    let guard = fs::read_to_string(repo().join("scripts/test-hang-guard.sh")).unwrap();
    assert!(
        guard.contains("${CADAI_TEST_HANG_LIMIT:-1200}"),
        "default hang limit 1200 s:\n{guard}"
    );
}

/// Review check: a binary that hangs after all its tests printed a result names no test, and
/// says so.
#[test]
fn a_binary_that_hangs_after_its_tests_says_so() {
    let sleep = (2 * HANG_GUARD).as_secs();
    let root = fixture(
        "after",
        &format!(
            "echo 'test fast_one ... ok'\necho 'test slow_one ... ok'\n\
             echo 'test slow_two ... ok'\nready\nsleep {sleep}"
        ),
    );
    let out = guard(&root, "1");
    let all = text(&out);
    assert!(!out.status.success(), "{all}");
    assert!(
        all.lines()
            .any(|l| l == "== unfinished tests: (none; the binary hung after its tests)"),
        "{all}"
    );
    fs::remove_dir_all(root).unwrap();
}

/// Review check: cargo's coloured output (`CARGO_TERM_COLOR=always`) does not turn the guard
/// off.
#[test]
fn coloured_cargo_output_keeps_the_guard() {
    let sleep = (2 * HANG_GUARD).as_secs();
    let root = fixture(
        "color",
        &format!("echo 'test fast_one ... ok'\nready\nsleep {sleep}"),
    );
    let out = guard_env(&root, "1", &[("CARGO_TERM_COLOR", "always")]);
    let all = text(&out);
    assert!(!out.status.success(), "{all}");
    assert!(
        all.lines()
            .any(|l| l.starts_with("== hang: test binary tests/fake.rs")),
        "{all}"
    );
    fs::remove_dir_all(root).unwrap();
}

/// The delay before a slow binary prints its result lines: longer than the 1 s fixture limit.
const SLOW_START: u64 = 5;

/// T261: a binary that prints its result lines later than the limit still gets the right
/// unfinished-test list.
#[test]
fn a_binary_that_prints_late_gets_the_right_unfinished_tests() {
    let sleep = (2 * HANG_GUARD).as_secs();
    let root = fixture(
        "late",
        &format!("sleep {SLOW_START}\necho 'test fast_one ... ok'\nready\nsleep {sleep}"),
    );
    let out = guard(&root, "1");
    let all = text(&out);
    assert!(!out.status.success(), "{all}");
    assert!(all.contains("test fast_one ... ok"), "{all}");
    assert!(
        all.lines()
            .any(|l| l == "== unfinished tests: slow_one slow_two"),
        "{all}"
    );
    fs::remove_dir_all(root).unwrap();
}

/// T261: a binary that prints all its results later than the limit, then hangs, names no test.
#[test]
fn a_binary_that_prints_late_and_hangs_after_its_tests_says_so() {
    let sleep = (2 * HANG_GUARD).as_secs();
    let root = fixture(
        "late-after",
        &format!(
            "sleep {SLOW_START}\necho 'test fast_one ... ok'\necho 'test slow_one ... ok'\n\
             echo 'test slow_two ... ok'\nready\nsleep {sleep}"
        ),
    );
    let out = guard(&root, "1");
    let all = text(&out);
    assert!(!out.status.success(), "{all}");
    assert!(
        all.lines()
            .any(|l| l == "== unfinished tests: (none; the binary hung after its tests)"),
        "{all}"
    );
    fs::remove_dir_all(root).unwrap();
}
