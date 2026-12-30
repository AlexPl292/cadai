//! T302: `cad eval|inspect FILE --part NAME` on a tool of separate solids (a union of
//! disjoint shapes, a cut that splits) reports it like a group, with one tool note; the
//! output of a program still must be one part.
//!
//! Provenance of expected values: analytic.
//! - `bead`: triangle (13.2, 21), (13.7, 22), (13.2, 22) in the YZ plane, area ½·0.5·1 =
//!   0.25, extruded 10 along +X and moved −5: x −5..5. `beads` = bead and its XZ mirror:
//!   volume 2·0.25·10 = 5, bbox x −5..5, y −13.7..13.7, z 21..22; 5 faces per prism, 10.
//! - `cut`: plate 54.8 × 30.8 × 2 minus a slot 2 wide across it: 2 solids, volume
//!   54.8·30.8·2 − 2·30.8·2 = 3252.48.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PROGRAM: &str = "plate = box(54.8, 30.8, 2).move(-27.4, -15.4, 25)\n\
    bead = polygon([[13.2, 21], [13.7, 22], [13.2, 22]], plane=YZ).extrude(10).move(-5, 0, 0)\n\
    beads = bead + bead.mirror(XZ)\n\
    cut = plate - box(2, 40, 2).move(-1, -20, 25)\n\
    result = plate + beads.move(0, 0, 4)\n";

/// `beads` as a group: the report the tool must match.
const GROUPED: &str = "plate = box(54.8, 30.8, 2).move(-27.4, -15.4, 25)\n\
    bead = polygon([[13.2, 21], [13.7, 22], [13.2, 22]], plane=YZ).extrude(10).move(-5, 0, 0)\n\
    beads = group([bead, bead.mirror(XZ)])\n\
    result = plate + beads.move(0, 0, 4)\n";

fn file(test: &str, name: &str, src: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("part_tool")
        .join(test);
    std::fs::create_dir_all(&d).unwrap();
    let p = d.join(name);
    std::fs::write(&p, src).unwrap();
    p
}

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

/// Stdout and stderr of a command that must succeed.
fn ok(o: &Output) -> (String, String) {
    let (out, err) = (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    );
    assert_eq!(
        o.status.code(),
        Some(0),
        "exit code; stdout:\n{out}\nstderr:\n{err}"
    );
    (out, err)
}

/// The number after `key ` in the line that starts with `line_start`.
fn number(out: &str, line_start: &str, key: &str) -> f64 {
    let line = out
        .lines()
        .find(|l| l.starts_with(line_start))
        .unwrap_or_else(|| panic!("no line `{line_start}` in:\n{out}"));
    let rest = &line[line.find(&format!("{key} ")).unwrap_or_else(|| {
        panic!("no `{key}` in {line:?}");
    }) + key.len()
        + 1..];
    rest.split_whitespace().next().unwrap().parse().unwrap()
}

fn line<'a>(out: &'a str, start: &str) -> &'a str {
    out.lines()
        .find(|l| l.starts_with(start))
        .unwrap_or_else(|| panic!("no line `{start}` in:\n{out}"))
}

/// The single line that names the tool, which must be a note, not a warning or an error.
fn tool_line<'a>(out: &'a str, name: &str) -> &'a str {
    let lines: Vec<&str> = out
        .lines()
        .filter(|l| l.contains("separate solids"))
        .collect();
    assert_eq!(lines.len(), 1, "one tool line expected in:\n{out}");
    let l = lines[0];
    assert!(l.starts_with("note: "), "{l:?} is not a note");
    for w in [
        &format!("`{name}`"),
        "tool",
        "2 separate solids",
        "joined",
        "cut",
    ] {
        assert!(l.contains(w), "{l:?} lacks {w:?}");
    }
    l
}

#[test]
fn eval_part_reports_a_disjoint_union_like_a_group() {
    let m = file("union", "m.cad", PROGRAM);
    let (out, err) = ok(&cad(&["eval", m.to_str().unwrap(), "--part", "beads"]));
    assert!(!err.contains("error"), "stderr:\n{err}");
    assert_eq!(line(&out, "part `beads`"), "part `beads`: valid, 2 solids");
    let volume = number(&out, "volume", "volume");
    assert!((volume - 5.0).abs() < 1e-6, "volume {volume}");
    assert_eq!(line(&out, "bbox"), "bbox x -5..5 y -13.7..13.7 z 21..22");
    tool_line(&out, "beads");

    let g = file("union", "g.cad", GROUPED);
    let (grouped, _) = ok(&cad(&["eval", g.to_str().unwrap(), "--part", "beads"]));
    for start in ["part `beads`", "volume", "bbox", "faces"] {
        assert_eq!(line(&out, start), line(&grouped, start), "line {start}");
    }
}

#[test]
fn eval_part_reports_a_splitting_cut_as_a_tool() {
    let m = file("cut", "m.cad", PROGRAM);
    let (out, err) = ok(&cad(&["eval", m.to_str().unwrap(), "--part", "cut"]));
    assert!(!err.contains("error"), "stderr:\n{err}");
    assert_eq!(line(&out, "part `cut`"), "part `cut`: valid, 2 solids");
    let volume = number(&out, "volume", "volume");
    assert!((volume - 3252.48).abs() < 1e-6, "volume {volume}");
    tool_line(&out, "cut");
}

#[test]
fn inspect_part_lists_the_faces_of_both_solids() {
    let m = file("inspect", "m.cad", PROGRAM);
    let (out, _) = ok(&cad(&["inspect", m.to_str().unwrap(), "--part", "beads"]));
    assert_eq!(line(&out, "faces"), "faces 10");
    let faces = out.lines().filter(|l| l.starts_with('f')).count();
    assert_eq!(faces, 11, "header + 10 face lines in:\n{out}");
    // Both prisms: faces on the +Y and on the −Y side.
    assert!(out.contains("center=(0, 13.45, 22)"), "{out}");
    assert!(out.contains("center=(0, -13.45, 22)"), "{out}");
}

#[test]
fn the_whole_program_still_evaluates_and_a_tool_output_still_fails() {
    let m = file("output", "m.cad", PROGRAM);
    ok(&cad(&["eval", m.to_str().unwrap()]));

    let union_out = PROGRAM.replace("result = plate + beads.move(0, 0, 4)\n", "result = beads\n");
    let u = file("output", "u.cad", &union_out);
    let o = cad(&["eval", u.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        err.contains("`+` (union) in `beads` gives 2 separate solids")
            && err.contains("works only as a tool"),
        "{err}"
    );

    let cut_out = PROGRAM.replace("result = plate + beads.move(0, 0, 4)\n", "");
    let c = file("output", "c.cad", &cut_out);
    let o = cad(&["eval", c.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        err.contains("`-` (difference) in `cut` splits the part into 2 separate solids")
            && err.contains("works only as a tool"),
        "{err}"
    );
}
