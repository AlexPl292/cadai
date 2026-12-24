//! T262 acceptance checks: the `expect ok:` line names a quantity as a whole only when
//! every component check of it passes (`bbox` = `bbox x`, `bbox y`, `bbox z`).
//!
//! Provenance of expected values: analytic.
//! - `box(10, 20, 30)`: bbox size 10 × 20 × 30, V = 6000.
//! - `bbox=[11, 20, 30]`: x 10 vs 11 → diff −1, −1/11 = −9.09 %; y and z exact.
//! - tol=0.01 → `tol 1 %`.
//! - Position: the `expect` call at its name, line 2, col 1 (parser convention).

use cad_kernel::OcctKernel;
use cad_lang::Session;

fn observe(src: &str) -> String {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(src)
        .unwrap_or_else(|e| panic!("expected success for {src:?}, got: {e}"))
}

/// Items of the `expect ok:` line, or `None` without one.
fn ok_items(obs: &str) -> Option<Vec<String>> {
    obs.lines()
        .find_map(|l| l.strip_prefix("expect ok: "))
        .map(|rest| rest.split(", ").map(|s| s.trim().to_string()).collect())
}

const BOX: &str = "result = box(10, 20, 30)\n";

#[test]
fn a_bbox_wrong_in_x_is_not_listed_as_ok() {
    let obs = observe(&format!(
        "{BOX}expect(result, bbox=[11, 20, 30], volume=6000, tol=0.01)\n"
    ));
    let items = ok_items(&obs).unwrap_or_else(|| panic!("no `expect ok` line in:\n{obs}"));
    assert!(items.iter().any(|i| i == "volume"), "{obs}");
    assert!(
        !items.iter().any(|i| i == "bbox"),
        "bare bbox on the ok line:\n{obs}"
    );
    // Only the passing components may be named.
    for i in &items {
        assert!(
            ["volume", "bbox y", "bbox z", "y", "z"].contains(&i.as_str()),
            "unexpected ok item {i:?}:\n{obs}"
        );
    }
    assert!(
        obs.lines().any(|l| l
            == "expect FAILED line 2, col 1: bbox x 10, expected 11 (diff -1, -9.09 %; tol 1 %)"),
        "FAILED line changed:\n{obs}"
    );
}

#[test]
fn a_partly_wrong_bbox_alone_is_not_listed_as_ok() {
    let obs = observe(&format!(
        "{BOX}expect(result, bbox=[10, 21, 30], tol=0.01)\n"
    ));
    if let Some(items) = ok_items(&obs) {
        assert!(
            !items.iter().any(|i| i == "bbox"),
            "bare bbox on the ok line:\n{obs}"
        );
    }
    assert!(obs.contains("FAILED line 2, col 1: bbox y 20"), "{obs}");
}

#[test]
fn no_ok_line_when_every_check_fails() {
    let obs = observe(&format!(
        "{BOX}expect(result, bbox=[11, 21, 31], volume=1, tol=0.01)\n"
    ));
    assert!(ok_items(&obs).is_none(), "{obs}");
    assert_eq!(obs.matches("expect FAILED").count(), 4, "{obs}");
}

#[test]
fn a_fully_passing_bbox_is_listed_as_a_whole() {
    let obs = observe(&format!(
        "{BOX}expect(result, bbox=[10, 20, 30], volume=6001, tol=0.0001)\n"
    ));
    let items = ok_items(&obs).unwrap_or_else(|| panic!("no `expect ok` line in:\n{obs}"));
    assert_eq!(items, ["bbox"], "{obs}");
}
