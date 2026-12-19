//! T151: the LICENSE file at the repo root.
//!
//! Provenance of expected values: the GNU LGPL v2.1 text at
//! `https://www.gnu.org/licenses/old-licenses/lgpl-2.1.txt`, fetched 2026-12-19
//! (501 lines, sha256 below). Not derived from any cadai output.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// sha256 of the gnu.org LGPL v2.1 text.
const GNU_LGPL_21_SHA256: &str = "20e50fe7aae3e56378ebf0417d9de904f55a0e61e4df315333e632a4d3555d95";

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn license() -> Vec<u8> {
    std::fs::read(root().join("LICENSE")).expect("LICENSE at the repo root")
}

#[test]
fn license_names_lgpl_21() {
    let text = String::from_utf8(license()).expect("LICENSE is UTF-8");
    assert!(
        text.contains("GNU LESSER GENERAL PUBLIC LICENSE"),
        "LICENSE is not the LGPL"
    );
    assert!(text.contains("Version 2.1"), "LICENSE is not version 2.1");
}

#[test]
fn license_is_the_unmodified_gnu_text() {
    let hash: String = Sha256::digest(license())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        hash, GNU_LGPL_21_SHA256,
        "LICENSE differs from the gnu.org LGPL v2.1 text"
    );
}

#[test]
fn readme_license_section_links_the_file() {
    let readme = std::fs::read_to_string(root().join("README.md")).expect("README.md");
    let section = readme
        .split("\n## License")
        .nth(1)
        .expect("README has a `## License` section");
    let section = section.split("\n## ").next().unwrap_or(section);
    assert!(
        section.contains("](LICENSE)"),
        "the README License section does not link LICENSE:\n{section}"
    );
}
