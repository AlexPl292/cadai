//! T008 acceptance checks: session transactions (atomic eval, undo, checkpoints) and the
//! compact observation text.
//!
//! Provenance of expected values: analytic.
//! - `box(80, 50, 12)`: V = 80·50·12 = 48000; A = 2(80·50 + 80·12 + 50·12) = 11120;
//!   6 planar faces, 12 edges; bbox x 0..80, y 0..50, z 0..12.
//! - Minus a through cylinder r = 5, h = 12: V = 48000 − π·25·12 = 47057.5222 (6 digits:
//!   47057.5); A = 11120 − 2·π·25 + 2·π·5·12 = 11339.9115 (11339.9); 7 faces
//!   (6 planes + 1 cylinder); bbox unchanged.
//! - `cylinder(r=1, h=1)`: V = π = 3.14159; A = 4π = 12.5664; bbox x −1..1, y −1..1, z 0..1.
//! - Feature summary: the box statement tags its 6 faces; the cylinder statement tags the one
//!   cylindrical face left after the cut.
//! - Token estimate (conservative, no tokenizer in the repo): punctuation char = 1 token,
//!   letter run = ceil(len/4), digit run = ceil(len/3); whitespace is free.

use std::fs;
use std::path::Path;

use cad_kernel::OcctKernel;
use cad_lang::Session;

const BOX: &str = "plate = box(80, 50, 12)\n";
const HOLED: &str =
    "plate = box(80, 50, 12)\nhole = cylinder(r=5, h=12).move(40, 25, 0)\nresult = plate - hole\n";

fn tokens(text: &str) -> usize {
    let mut n = 0;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphabetic() || chars[i] == '_') {
                i += 1;
            }
            n += (i - start).div_ceil(4);
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            n += (i - start).div_ceil(3);
        } else {
            n += 1;
            i += 1;
        }
    }
    n
}

fn line_with<'a>(text: &'a str, word: &str) -> &'a str {
    text.lines()
        .find(|l| l.contains(word))
        .unwrap_or_else(|| panic!("no line with `{word}` in:\n{text}"))
}

#[test]
fn first_eval_observes_the_whole_part() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let obs = s.eval(BOX).expect("box evaluates");
    for want in [
        "valid",
        "1 solid",
        "volume 48000",
        "area 11120",
        "bbox x 0..80 y 0..50 z 0..12",
        "faces 6 (plane 6)",
        "edges 12",
        "features: plate 6",
    ] {
        assert!(obs.contains(want), "missing `{want}` in:\n{obs}");
    }
    assert!(
        !obs.contains("was"),
        "a first observation has no diff:\n{obs}"
    );
    assert_eq!(s.source(), Some(BOX));
}

#[test]
fn numbers_have_six_significant_digits_and_no_tolerance_noise() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let obs = s
        .eval("c = cylinder(r=1, h=1)\n")
        .expect("cylinder evaluates");
    for want in [
        "volume 3.14159",
        "area 12.5664",
        "bbox x -1..1 y -1..1 z 0..1",
    ] {
        assert!(obs.contains(want), "missing `{want}` in:\n{obs}");
    }
}

#[test]
fn second_eval_shows_previous_values_and_added_features() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(BOX).expect("box evaluates");
    let obs = s.eval(HOLED).expect("holed plate evaluates");
    for want in [
        "volume 47057.5 (was 48000)",
        "area 11339.9 (was 11120)",
        "faces 7 (was 6)",
        "cylinder 1",
        "plate 6, hole 1",
        "added: hole",
    ] {
        assert!(obs.contains(want), "missing `{want}` in:\n{obs}");
    }
    let bbox = line_with(&obs, "bbox");
    assert!(!bbox.contains("was"), "bbox did not change:\n{obs}");
    assert!(!obs.contains("removed"), "nothing was removed:\n{obs}");
}

#[test]
fn same_model_again_says_no_change() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(HOLED).expect("holed plate evaluates");
    let obs = s.eval(HOLED).expect("holed plate evaluates");
    assert!(obs.contains("no change"), "expected `no change` in:\n{obs}");
    assert!(!obs.contains("was"), "{obs}");
}

#[test]
fn failed_eval_keeps_the_previous_model() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(HOLED).expect("holed plate evaluates");
    let before = s.snapshot().cloned();
    for bad in [
        // parse error
        "plate = box(80, 50,\n",
        // evaluation error: unknown name
        "plate = bx(80, 50, 12)\n",
        // kernel error: fillet radius larger than the part
        "plate = box(10, 10, 10)\nresult = plate.edges(\"|Z\").fillet(100)\n",
    ] {
        assert!(s.eval(bad).is_err(), "`{bad}` must fail");
        assert_eq!(s.source(), Some(HOLED), "source rolled back after `{bad}`");
        assert_eq!(
            s.snapshot().cloned(),
            before,
            "model rolled back after `{bad}`"
        );
    }
    // The next observation diffs against the kept model, not the failed one.
    let obs = s.eval(BOX).expect("box evaluates");
    assert!(obs.contains("volume 48000 (was 47057.5)"), "{obs}");
}

#[test]
fn failed_eval_on_empty_session_leaves_it_empty() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    assert!(s.eval("plate = bx(1, 1, 1)\n").is_err());
    assert_eq!(s.source(), None);
    assert!(s.model().is_none());
}

#[test]
fn undo_returns_to_the_previous_model() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(BOX).expect("box evaluates");
    s.eval(HOLED).expect("holed plate evaluates");
    let obs = s.undo().expect("one step to undo");
    assert_eq!(s.source(), Some(BOX));
    assert!(obs.contains("volume 48000 (was 47057.5)"), "{obs}");
    assert!(obs.contains("removed: hole"), "{obs}");
    let e = s.undo().expect_err("nothing left to undo");
    assert!(e.message.contains("nothing to undo"), "{e}");
    assert_eq!(s.source(), Some(BOX), "a failed undo changes nothing");
}

#[test]
fn undo_on_a_fresh_session_is_an_error() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let e = s.undo().expect_err("fresh session");
    assert!(e.message.contains("nothing to undo"), "{e}");
    assert!(!e.hint.is_empty());
}

#[test]
fn failed_eval_after_undo_keeps_the_undone_state() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(BOX).expect("box evaluates");
    s.eval(HOLED).expect("holed plate evaluates");
    s.undo().expect("undo");
    assert!(s.eval("plate = box(80, 50,\n").is_err());
    assert_eq!(s.source(), Some(BOX));
}

#[test]
fn checkpoint_restore_and_undo_of_restore() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(BOX).expect("box evaluates");
    s.checkpoint("base").expect("checkpoint");
    s.eval(HOLED).expect("holed plate evaluates");
    let obs = s.restore("base").expect("restore");
    assert_eq!(s.source(), Some(BOX));
    assert!(obs.contains("volume 48000 (was 47057.5)"), "{obs}");
    s.undo().expect("a restore can be undone");
    assert_eq!(s.source(), Some(HOLED));
}

#[test]
fn restore_of_unknown_checkpoint_lists_known_names() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(BOX).expect("box evaluates");
    s.checkpoint("base").expect("checkpoint");
    s.checkpoint("second").expect("checkpoint");
    let e = s.restore("bsae").expect_err("unknown name");
    let text = e.to_string();
    assert!(text.contains("bsae"), "{text}");
    assert!(text.contains("base") && text.contains("second"), "{text}");
    assert_eq!(s.source(), Some(BOX));
}

#[test]
fn checkpoint_on_an_empty_session_is_an_error() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let e = s.checkpoint("base").expect_err("no model yet");
    assert!(!e.message.is_empty() && !e.hint.is_empty());
}

#[test]
fn observation_of_every_golden_part_fits_the_budget() {
    let parts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evals/parts");
    let mut n = 0;
    for entry in fs::read_dir(&parts).expect("evals/parts exists") {
        let path = entry.expect("dir entry").path().join("model.cad");
        let Ok(src) = fs::read_to_string(&path) else {
            continue;
        };
        let k = OcctKernel;
        let mut s = Session::new(&k);
        let first = s.eval(&src).expect("golden part evaluates");
        assert!(
            tokens(&first) <= 150,
            "{} tokens for {}:\n{first}",
            tokens(&first),
            path.display()
        );
        let mut s = Session::new(&k);
        s.eval("seed = box(1, 2, 3)\n").expect("box evaluates");
        let diff = s.eval(&src).expect("golden part evaluates");
        assert!(
            tokens(&diff) <= 150,
            "{} tokens for diff of {}:\n{diff}",
            tokens(&diff),
            path.display()
        );
        n += 1;
    }
    assert!(n >= 12, "expected all golden parts, saw {n}");
}

fn holes(count: usize) -> String {
    let mut src = String::from("p0 = box(400, 20, 5)\n");
    for i in 1..=count {
        src.push_str(&format!(
            "p{i} = p{} - cylinder(r=2, h=5).move({}, 10, 0)\n",
            i - 1,
            i * 12
        ));
    }
    src
}

#[test]
fn observation_of_a_thirty_feature_part_fits_the_budget() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let first = s.eval(&holes(30)).expect("30 holes evaluate");
    assert!(tokens(&first) <= 150, "{} tokens:\n{first}", tokens(&first));
    assert!(first.contains("more"), "long feature list is cut:\n{first}");
    s.eval(&holes(29)).expect("29 holes evaluate");
    let diff = s.eval(&holes(30)).expect("30 holes evaluate");
    assert!(tokens(&diff) <= 150, "{} tokens:\n{diff}", tokens(&diff));
    assert!(diff.contains("added: p30"), "{diff}");
}

#[test]
fn token_estimate_is_conservative() {
    // Guard on the test helper itself: a 6-digit number costs 2, a word 1, `..` 2.
    assert_eq!(tokens("volume 123456"), 2 + 2);
    assert_eq!(tokens("x 0..80"), 1 + 1 + 2 + 1);
}

// Review checks.
// - `HOLED` with the cylinder replaced by `box(10, 10, 12).move(35, 20, 0)`: a through square
//   hole adds 4 planar faces, so 10 planes, no cylinder; the hole statement tags 4 faces
//   (was 1).
// - `box(1, 1, 1).move(100000.5, 0, 0)`: x spans 100000.5..100001.5; the extent is 1, so 6
//   digits of the extent keep the .5.

#[test]
fn changed_feature_and_face_type_counts_show_previous_values() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(HOLED).expect("holed plate evaluates");
    let square = HOLED.replace(
        "cylinder(r=5, h=12).move(40, 25, 0)",
        "box(10, 10, 12).move(35, 20, 0)",
    );
    let obs = s.eval(&square).expect("square hole evaluates");
    assert!(obs.contains("hole 4 (was 1)"), "{obs}");
    let faces = line_with(&obs, "faces");
    assert!(faces.contains("plane 10"), "{obs}");
    assert!(
        faces.contains("cylinder 1"),
        "previous type count visible:\n{obs}"
    );
}

#[test]
fn bbox_resolution_follows_the_part_extent() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let obs = s
        .eval("b = box(1, 1, 1).move(100000.5, 0, 0)\n")
        .expect("box evaluates");
    assert!(obs.contains("x 100000.5..100001.5"), "{obs}");
}
