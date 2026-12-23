//! T247 acceptance checks: a fillet that runs into a tangent contact at the end of a face
//! that an earlier round made, where the touching face belongs to a solid added after that
//! round (a boss whose top line lies in the top face), names that solid and a 0.001 nudge of
//! it, not "nothing to move by 0.001" or "round those edges on the part before the round".
//!
//! Provenance of the volumes (native build123d, the same construction,
//! `crates/cad-lang/tests/oracle/boss_nudged.py`, `oracle/measure.py` Gauss-Kronrod):
//! - boss axis at z = 16.999 (moved 0.001 down): 50586.535027357815;
//! - boss radius 12.999 at z = 17: 50585.22529406852.
//!
//! The tolerance 1e-5 · V covers the fillet faces that OCP's OCCT and cadai's OCCT build
//! independently (blend splines).

use std::path::Path;
use std::process::Command;

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const R: &str = "body = box(60, 24, 30, center=true).move(0, 0, 15)\n\
     rounded = body.edges(\">Z\").fillet(6)\n\
     boss = cylinder(13, 40).rotate(90, X).move(0, 20, 17)\n\
     withboss = rounded + boss\n\
     result = withboss.edges(created_by=boss).fillet(3)\n";

const BOSS: &str = "boss = cylinder(13, 40).rotate(90, X).move(0, 20, 17)";

const MOVED_VOLUME: f64 = 50586.535027357815;
const SHRUNK_VOLUME: f64 = 50585.22529406852;

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// The first backticked `.move(...)` in `hint`.
fn named_move(hint: &str) -> Option<String> {
    hint.split('`')
        .skip(1)
        .step_by(2)
        .find(|s| s.starts_with(".move("))
        .map(str::to_owned)
}

/// `src` evaluated: valid, one solid, its volume.
fn solid_volume(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{e}\n{src}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid: {src}");
    assert_eq!(OcctKernel.solids(m.result()).unwrap().len(), 1, "{src}");
    OcctKernel.volume(m.result()).unwrap()
}

/// `cad export` of `src` to STEP succeeds (it re-reads and compares the file).
fn exports(name: &str, src: &str) {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("later_solid_contact");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("{name}.cad"));
    std::fs::write(&file, src).unwrap();
    let step = dir.join(format!("{name}.step"));
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(["export", file.to_str().unwrap(), step.to_str().unwrap()])
        .output()
        .expect("run cad");
    assert!(
        o.status.success(),
        "cad export: {}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
}

#[test]
fn later_solid_at_the_contact_gets_a_nudge_hint() {
    let e = err(R);
    // `fillet` starts at column 42 of line 5 (counted with awk).
    assert_eq!((e.line, e.col), (5, 42), "{e}");
    assert!(e.message.contains("tangent contact"), "{e}");
    assert!(
        e.message.contains("cylinder") && e.message.contains("`boss`"),
        "names the boss surface that touches: {e}"
    );
    assert!(
        !e.hint.contains("nothing to move by 0.001"),
        "a nudge of the boss works: {e}"
    );
    assert!(
        !e.hint.contains("on `body`") && !e.hint.contains("Round those edges before"),
        "`body` has no boss edges: {e}"
    );
    assert!(e.hint.contains("0.001"), "names a 0.001 nudge: {e}");
    assert!(
        named_move(&e.hint).is_some() || e.hint.contains("12.999"),
        "names a move or a radius: {e}"
    );
}

#[test]
fn the_named_move_rounds_like_the_oracle() {
    let e = err(R);
    let m = named_move(&e.hint).unwrap_or_else(|| panic!("names a `.move(...)`: {e}"));
    let src = R.replace(BOSS, &format!("{BOSS}{m}"));
    let v = solid_volume(&src);
    assert!(
        (v - MOVED_VOLUME).abs() <= 1e-5 * MOVED_VOLUME,
        "volume {v}, expected {MOVED_VOLUME}"
    );
    exports("moved", &src);
}

#[test]
fn the_named_radius_rounds_like_the_oracle() {
    let e = err(R);
    assert!(e.hint.contains("12.999"), "names the radius 12.999: {e}");
    let src = R.replace("cylinder(13, 40)", "cylinder(12.999, 40)");
    let v = solid_volume(&src);
    assert!(
        (v - SHRUNK_VOLUME).abs() <= 1e-5 * SHRUNK_VOLUME,
        "volume {v}, expected {SHRUNK_VOLUME}"
    );
    exports("shrunk", &src);
}

/// Other sizes, an R8 round and the boss made inside the union statement: the
/// rule follows the faces at the contact, not this reproducer.
#[test]
fn other_sizes_get_the_same_hint_and_its_move_works() {
    let src = "body = box(80, 30, 40, center=true).move(0, 0, 20)\n\
         rounded = body.edges(\">Z\").fillet(8)\n\
         withboss = rounded + cylinder(10, 50).rotate(90, X).move(0, 25, 30)\n\
         result = withboss.edges(created_by=withboss).fillet(2)\n";
    let e = err(src);
    assert!(e.message.contains("`withboss`"), "{e}");
    assert!(!e.hint.contains("nothing to move by 0.001"), "{e}");
    assert!(!e.hint.contains("on `body`"), "{e}");
    let m = named_move(&e.hint).unwrap_or_else(|| panic!("names a `.move(...)`: {e}"));
    let fixed = src.replace(".move(0, 25, 30)", &format!(".move(0, 25, 30){m}"));
    solid_volume(&fixed);
}
