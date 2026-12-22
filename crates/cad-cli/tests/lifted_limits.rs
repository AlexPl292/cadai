//! T206 acceptance check (CLI part): with the time limits lifted (the gate's switch
//! `CADAI_LIFT_TIME_LIMITS`, here the per-thread hook `set_limits_lifted`), a slicer whose
//! `--help` takes longer than the 20 s identification limit, as on a loaded machine, is
//! still identified.
//!
//! Provenance: the help line is the first line of OrcaSlicer 2.5.4's `--help` (T169
//! Research, as in `slice_backends.rs`).

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use cad_cli::slice::{kind_of, Kind};
use cad_kernel::testing::set_limits_lifted;

fn slow_help_slicer() -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadai-lifted-help-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    let exe = d.join("slicer");
    std::fs::write(
        &exe,
        "#!/bin/sh\nsleep 21\nprintf '%s\\n' 'OrcaSlicer-2.5.4:'\n",
    )
    .unwrap();
    std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o755)).unwrap();
    exe
}

#[test]
fn a_slow_help_still_identifies_the_slicer() {
    let exe = slow_help_slicer();
    set_limits_lifted(Some(true));
    let kind = kind_of(&exe);
    set_limits_lifted(None);
    assert_eq!(kind, Ok(Kind::Orca));
}
