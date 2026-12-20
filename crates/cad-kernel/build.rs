//! Compiles the C++ shim and links OCCT.
//!
//! OCCT location, first match:
//! - `CADAI_OCCT=local`: the patched build of `scripts/build-occt.sh` in
//!   `third_party/occt/<version>/install`, version `CADAI_OCCT_VERSION` (default 7.9.3; see
//!   `third_party/occt/README.md`);
//! - `OCCT_PREFIX` (a directory with `include/opencascade` and `lib`);
//! - the Homebrew prefixes `/opt/homebrew/opt/opencascade` and `/usr/local/opt/opencascade`.
//!
//! The choice is exported as `CADAI_OCCT_SOURCE` (`local`, `prefix`, `homebrew`).

use std::path::{Path, PathBuf};

const OCCT_LIBS: &[&str] = &[
    "TKernel",
    "TKMath",
    "TKG2d",
    "TKG3d",
    "TKGeomBase",
    "TKBRep",
    "TKGeomAlgo",
    "TKTopAlgo",
    "TKPrim",
    "TKShHealing",
    "TKBO",
    "TKBool",
    "TKFillet",
    "TKOffset",
    "TKMesh",
    "TKXSBase",
    "TKDE",
    "TKDESTEP",
];

/// The local OCCT version when `CADAI_OCCT_VERSION` is unset: the version of Homebrew's
/// formula, the default of `scripts/build-occt.sh`.
const DEFAULT_LOCAL_VERSION: &str = "7.9.3";

fn has_occt(prefix: &Path) -> bool {
    prefix.join("include/opencascade/Standard.hxx").exists()
}

/// The OCCT install to build against and its source name.
fn occt_prefix() -> (PathBuf, &'static str) {
    println!("cargo:rerun-if-env-changed=CADAI_OCCT");
    println!("cargo:rerun-if-env-changed=OCCT_PREFIX");
    println!("cargo:rerun-if-env-changed=CADAI_OCCT_VERSION");
    match std::env::var("CADAI_OCCT").as_deref() {
        Ok("local") => {
            let version = match std::env::var("CADAI_OCCT_VERSION") {
                Ok(v) if !v.is_empty() => v,
                _ => DEFAULT_LOCAL_VERSION.to_string(),
            };
            let install = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../third_party/occt")
                .join(&version)
                .join("install");
            // Relink when the local build is reinstalled.
            println!(
                "cargo:rerun-if-changed={}",
                install.join("PATCHES").display()
            );
            if !has_occt(&install) {
                panic!(
                    "CADAI_OCCT=local with OCCT {version}, but {} holds no OCCT install. Run \
                     scripts/build-occt.sh {version} first, or unset CADAI_OCCT to use \
                     Homebrew's OCCT.",
                    install.display()
                );
            }
            let install = install.canonicalize().expect("canonical install path");
            return (install, "local");
        }
        Ok("") | Ok("homebrew") | Err(_) => {}
        Ok(other) => panic!(
            "CADAI_OCCT={other:?} is not a known OCCT build. Use CADAI_OCCT=local for the \
             patched build of scripts/build-occt.sh, or unset it for Homebrew's OCCT."
        ),
    }
    if let Some(p) = std::env::var_os("OCCT_PREFIX") {
        let p = PathBuf::from(p);
        if has_occt(&p) {
            return (p, "prefix");
        }
        panic!(
            "OCCT_PREFIX={} holds no include/opencascade/Standard.hxx. Point it to an OCCT \
             install, or unset it.",
            p.display()
        );
    }
    let candidates: Vec<PathBuf> = vec![
        "/opt/homebrew/opt/opencascade".into(),
        "/usr/local/opt/opencascade".into(),
    ];
    for c in &candidates {
        if has_occt(c) {
            return (c.clone(), "homebrew");
        }
    }
    panic!(
        "OCCT not found in {candidates:?}. Install it with `brew install opencascade`, \
         or set OCCT_PREFIX to a directory that contains include/opencascade and lib."
    );
}

fn main() {
    let (prefix, source) = occt_prefix();
    println!("cargo:rustc-env=CADAI_OCCT_SOURCE={source}");
    let include = prefix.join("include/opencascade");
    let lib = prefix.join("lib");

    cxx_build::bridge("src/ffi.rs")
        .file("cpp/shim.cpp")
        .include(&include)
        .std("c++17")
        // Must match the OCCT build (Homebrew OCCT has it: libTKernel exports
        // Standard_ErrorHandler::Callback::Callback). Enables OCC_CATCH_SIGNALS in guarded().
        .define("OCC_CONVERT_SIGNALS", None)
        .flag_if_supported("-Wno-deprecated-declarations")
        .compile("cadai_occt_shim");

    println!("cargo:rustc-link-search=native={}", lib.display());
    for l in OCCT_LIBS {
        println!("cargo:rustc-link-lib=dylib={l}");
    }
    println!("cargo:rustc-link-arg=-Wl,-rpath,{}", lib.display());

    println!("cargo:rerun-if-changed=src/ffi.rs");
    println!("cargo:rerun-if-changed=cpp/shim.cpp");
    println!("cargo:rerun-if-changed=cpp/shim.h");
}
