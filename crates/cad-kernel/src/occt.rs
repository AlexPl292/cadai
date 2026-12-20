//! Which OCCT build the kernel links: Homebrew's, a prefix from `OCCT_PREFIX`, or the local
//! patched build of `scripts/build-occt.sh` (`CADAI_OCCT=local`).

/// The OCCT library this process runs on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    /// Complete version of the linked library, e.g. `7.9.3`.
    pub version: String,
    /// True when the library has cadai's patch queue (`third_party/occt/<version>/patches`).
    pub patched: bool,
    /// Path of the loaded `TKernel` library.
    pub library: String,
}

/// The OCCT build chosen at compile time: `local`, `prefix` or `homebrew`.
pub fn source() -> &'static str {
    env!("CADAI_OCCT_SOURCE")
}

/// Reads the version, the patch marker and the library path from the loaded OCCT.
pub fn info() -> Info {
    let raw = crate::ffi::bridge::occt_info();
    Info {
        version: raw[0].clone(),
        patched: raw[1] == "1",
        library: raw[2].clone(),
    }
}
