//! Which OCCT the kernel links. `CADAI_OCCT=local` selects the patched build of
//! `scripts/build-occt.sh` (version `CADAI_OCCT_VERSION`, default 7.9.3); else
//! `OCCT_PREFIX`, else Homebrew. Run the gate once with each to check the builds.

use std::path::{Path, PathBuf};
use std::process::Command;

use cad_kernel::occt;

/// Provenance: Homebrew's formula is opencascade 7.9.3, and scripts/build-occt.sh pins
/// tag V7_9_3 with the formula's sha256.
const DEFAULT_VERSION: &str = "7.9.3";

/// Every version that `scripts/build-occt.sh` knows. Provenance of 8.0.2: tag V8_0_2 of
/// https://github.com/Open-Cascade-SAS/OCCT (release of 2026-11-22), the newest release tag
/// on 2026-12-20.
const KNOWN_VERSIONS: &[&str] = &["7.9.3", "8.0.2"];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The build that the environment of this test asks for. Cargo rebuilds the kernel when
/// `CADAI_OCCT` or `OCCT_PREFIX` changes, so the compiled choice must match it.
fn expected_source() -> &'static str {
    if std::env::var("CADAI_OCCT").as_deref() == Ok("local") {
        "local"
    } else if std::env::var_os("OCCT_PREFIX").is_some() {
        "prefix"
    } else {
        "homebrew"
    }
}

/// The local OCCT version that the environment asks for.
fn local_version() -> String {
    match std::env::var("CADAI_OCCT_VERSION") {
        Ok(v) if !v.is_empty() => v,
        _ => DEFAULT_VERSION.to_string(),
    }
}

#[test]
fn linked_occt_is_the_pinned_version() {
    let expected = match occt::source() {
        "local" => local_version(),
        _ => DEFAULT_VERSION.to_string(),
    };
    assert_eq!(occt::info().version, expected);
}

#[test]
fn compiled_source_follows_the_environment() {
    assert_eq!(occt::source(), expected_source());
}

#[test]
fn patch_marker_and_library_match_the_source() {
    let info = occt::info();
    if occt::source() == "local" {
        assert!(
            info.patched,
            "local build without the patch marker: {info:?}"
        );
        let dir = format!("third_party/occt/{}/install/lib/", local_version());
        assert!(
            info.library.contains(&dir),
            "local build loads {}, not a library in {dir}",
            info.library
        );
    } else {
        assert!(!info.patched, "stock OCCT reports a patch marker: {info:?}");
        assert!(
            !info.library.contains("third_party/occt"),
            "stock build loads the local library {}",
            info.library
        );
    }
    assert!(info.library.contains("libTKernel"), "{info:?}");
}

fn queued_patches(version: &str) -> Vec<String> {
    let dir = repo_root()
        .join("third_party/occt")
        .join(version)
        .join("patches");
    let mut queued: Vec<String> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("no patch queue {}: {e}", dir.display()))
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".patch"))
        .collect();
    queued.sort();
    queued
}

#[test]
fn local_install_records_every_queued_patch() {
    if occt::source() != "local" {
        return;
    }
    let version = local_version();
    let root = repo_root().join("third_party/occt").join(&version);
    let applied = std::fs::read_to_string(root.join("install/PATCHES")).unwrap();
    let applied: Vec<&str> = applied.lines().collect();
    assert_eq!(
        applied,
        queued_patches(&version),
        "the local install is stale: rerun scripts/build-occt.sh {version}"
    );
}

#[test]
fn every_known_version_has_a_patch_queue_with_the_marker() {
    for version in KNOWN_VERSIONS {
        let queued = queued_patches(version);
        assert!(
            queued.first().map(String::as_str) == Some("0001-cadai-patch-marker.patch"),
            "OCCT {version}: the queue must start with the marker patch: {queued:?}"
        );
    }
}

#[test]
fn patch_queue_is_documented() {
    let root = repo_root().join("third_party/occt");
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    for needle in [
        "7.9.3",
        "8.0.2",
        "LGPL",
        "scripts/build-occt.sh",
        "CADAI_OCCT=local",
        "CADAI_OCCT_VERSION",
    ] {
        assert!(readme.contains(needle), "README lacks `{needle}`");
    }
}

#[test]
fn build_script_pins_every_known_version() {
    let script = std::fs::read_to_string(repo_root().join("scripts/build-occt.sh")).unwrap();
    // Provenance: 7.9.3 = Homebrew formula sha256; 8.0.2 = sha256 of the GitHub tag archive
    // (two downloads on 2026-12-20 gave the same digest).
    for pin in [
        "V7_9_3",
        "5ecf094ec6b12d5413dfb851d8c3590c354058aee556e32e408bdfbf8c357d57",
        "V8_0_2",
        "4b3ecaa559cd4f772a8a763668ca692bf79a36b05c41e8871139eb8d4625de9c",
    ] {
        assert!(script.contains(pin), "build-occt.sh lacks the pin `{pin}`");
    }
}

#[test]
fn build_script_rejects_an_unknown_version_before_any_work() {
    let root = repo_root();
    let out = Command::new("bash")
        .arg(root.join("scripts/build-occt.sh"))
        .arg("9.9.9")
        .output()
        .expect("run build-occt.sh");
    assert!(!out.status.success(), "an unknown version must fail");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("9.9.9"), "names the version: {err}");
    for v in KNOWN_VERSIONS {
        assert!(err.contains(v), "lists the known version {v}: {err}");
    }
    assert!(
        !root.join("third_party/occt/9.9.9").exists(),
        "an unknown version must create no directory"
    );
}
