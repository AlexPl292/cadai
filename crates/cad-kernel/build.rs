//! Compiles the C++ shim and links OCCT.
//!
//! OCCT location: `OCCT_PREFIX` (a directory with `include/opencascade` and `lib`),
//! else the Homebrew prefixes `/opt/homebrew/opt/opencascade` and `/usr/local/opt/opencascade`.

use std::path::PathBuf;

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

fn occt_prefix() -> PathBuf {
    println!("cargo:rerun-if-env-changed=OCCT_PREFIX");
    let candidates: Vec<PathBuf> = match std::env::var_os("OCCT_PREFIX") {
        Some(p) => vec![PathBuf::from(p)],
        None => vec![
            "/opt/homebrew/opt/opencascade".into(),
            "/usr/local/opt/opencascade".into(),
        ],
    };
    for c in &candidates {
        if c.join("include/opencascade/Standard.hxx").exists() {
            return c.clone();
        }
    }
    panic!(
        "OCCT not found in {candidates:?}. Install it with `brew install opencascade`, \
         or set OCCT_PREFIX to a directory that contains include/opencascade and lib."
    );
}

fn main() {
    let prefix = occt_prefix();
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
