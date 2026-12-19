//! Which OCCT the kernel links. `CADAI_OCCT=local` selects the patched build of
//! `scripts/build-occt.sh`; else `OCCT_PREFIX`, else Homebrew. Run the gate once with each
//! to check both builds.

use std::path::{Path, PathBuf};

use cad_kernel::occt;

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

#[test]
fn linked_occt_is_the_pinned_version() {
    // Provenance: Homebrew's formula is opencascade 7.9.3, and scripts/build-occt.sh pins
    // tag V7_9_3 with the formula's sha256.
    assert_eq!(occt::info().version, "7.9.3");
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
        assert!(
            info.library.contains("third_party/occt/install/lib/"),
            "local build loads {}",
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

#[test]
fn local_install_records_every_queued_patch() {
    if occt::source() != "local" {
        return;
    }
    let root = repo_root().join("third_party/occt");
    let applied = std::fs::read_to_string(root.join("install/PATCHES")).unwrap();
    let mut queued: Vec<String> = std::fs::read_dir(root.join("patches"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".patch"))
        .collect();
    queued.sort();
    let applied: Vec<&str> = applied.lines().collect();
    assert_eq!(
        applied, queued,
        "the local install is stale: rerun scripts/build-occt.sh"
    );
}

#[test]
fn patch_queue_is_documented() {
    let root = repo_root().join("third_party/occt");
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    for needle in ["7.9.3", "LGPL", "scripts/build-occt.sh", "CADAI_OCCT=local"] {
        assert!(readme.contains(needle), "README lacks `{needle}`");
    }
    let patches = std::fs::read_dir(root.join("patches"))
        .unwrap()
        .filter(|e| e.as_ref().unwrap().path().extension() == Some("patch".as_ref()))
        .count();
    assert!(patches >= 1, "the patch queue is empty");
}
