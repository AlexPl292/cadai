//! T217: `cad eval|inspect|export FILE --part NAME` evaluates the program only up to the last
//! assignment of NAME, and `cad <command> --help`.
//!
//! Provenance of expected values: analytic.
//! - `solid` = box(40, 40, 10) minus a cylinder r 5 through it: volume 40·40·10 − π·5²·10 =
//!   16000 − 250·π; 6 planes (4 sides, top and bottom) + 1 cylinder = 7 faces.
//! - The text for `solid` is the text of the program that stops after it.

use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use cad_kernel::{Kernel, OcctKernel};

/// `solid` is good; the fillet of line 3 fails (two rounds of R30 on faces 40 wide).
const LATE_FAILURE: &str = "plate = box(40, 40, 10)\n\
                            solid = plate - cylinder(5, 30).move(20, 20, -5)\n\
                            result = solid.edges(\"|Z\").fillet(30)\n";
const STOPS_AFTER_SOLID: &str = "plate = box(40, 40, 10)\n\
                                 solid = plate - cylinder(5, 30).move(20, 20, -5)\n";

fn solid_volume() -> f64 {
    16000.0 - 250.0 * PI
}

fn file(test: &str, name: &str, src: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("part_prefix")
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

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

/// Stdout and stderr of a command that must succeed.
fn ok(o: &Output) -> (String, String) {
    assert_eq!(
        o.status.code(),
        Some(0),
        "exit code; stdout:\n{}\nstderr:\n{}",
        stdout(o),
        stderr(o)
    );
    (stdout(o), stderr(o))
}

/// Stderr of a command whose model must fail (exit code 1, not a usage error or a panic).
fn fails(o: &Output) -> String {
    let err = stderr(o);
    assert_eq!(o.status.code(), Some(1), "exit code; stderr:\n{err}");
    err
}

/// The lines of `out` that say the program was evaluated only up to a part.
fn cut_notes(out: &(String, String)) -> Vec<String> {
    out.0
        .lines()
        .chain(out.1.lines())
        .filter(|l| l.contains("only up to"))
        .map(str::to_string)
        .collect()
}

#[test]
fn inspect_part_before_a_failing_statement() {
    let late = file("inspect", "late.cad", LATE_FAILURE);
    let short = file("inspect", "short.cad", STOPS_AFTER_SOLID);
    for select in [
        None,
        Some("edges(\"|Z\")"),
        Some("faces(type=\"cylinder\")"),
    ] {
        let args = |f: &Path| {
            let mut a = vec![
                "inspect".to_string(),
                f.to_str().unwrap().to_string(),
                "--part".to_string(),
                "solid".to_string(),
            ];
            if let Some(s) = select {
                a.extend(["--select".to_string(), s.to_string()]);
            }
            a
        };
        let run = |f: &Path| {
            let a = args(f);
            ok(&cad(&a.iter().map(String::as_str).collect::<Vec<_>>()))
        };
        let got = run(&late);
        let want = run(&short);
        assert_eq!(got.0, want.0, "{select:?}: the text of the short program");
        assert_eq!(cut_notes(&got).len(), 1, "{got:?}");
        assert!(cut_notes(&got)[0].contains("`solid`"), "{got:?}");
        assert!(cut_notes(&want).is_empty(), "nothing left out: {want:?}");
        if select.is_none() {
            let faces = |kind: &str| {
                got.0
                    .lines()
                    .filter(|l| l.starts_with('f') && l.contains(&format!(" {kind} tags=")))
                    .count()
            };
            assert!(got.0.starts_with("faces 7\n"), "{}", got.0);
            assert_eq!((faces("plane"), faces("cylinder")), (6, 1), "{}", got.0);
        }
    }
}

#[test]
fn eval_part_before_a_failing_statement() {
    let late = file("eval", "late.cad", LATE_FAILURE);
    let out = ok(&cad(&["eval", late.to_str().unwrap(), "--part", "solid"]));
    assert!(out.0.starts_with("part `solid`: valid, 1 solid"), "{out:?}");
    assert!(!out.0.contains("`result`"), "{out:?}");
    let volume: f64 = out
        .0
        .split("volume ")
        .nth(1)
        .and_then(|r| r.split_whitespace().next())
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| panic!("volume: {out:?}"));
    // The observation has 6 significant digits.
    assert!((volume - solid_volume()).abs() <= 0.05, "{volume}");
    assert_eq!(cut_notes(&out).len(), 1, "{out:?}");
}

#[test]
fn export_part_before_a_failing_statement() {
    let late = file("export", "late.cad", LATE_FAILURE);
    let late = late.to_str().unwrap();
    let dir = Path::new(late).parent().unwrap();
    let step = dir.join("out.step");
    let png = dir.join("out.png");
    for p in [&step, &png] {
        let _ = std::fs::remove_file(p);
    }
    let out = ok(&cad(&[
        "export",
        late,
        step.to_str().unwrap(),
        "--part",
        "solid",
    ]));
    assert_eq!(cut_notes(&out).len(), 1, "{out:?}");
    let shape = OcctKernel.import_step(&step).unwrap();
    let v = OcctKernel.volume(&shape).unwrap();
    assert!((v - solid_volume()).abs() < 1e-6, "volume {v}");

    ok(&cad(&[
        "export",
        late,
        png.to_str().unwrap(),
        "--part",
        "solid",
        "--view",
        "sheet",
    ]));
    assert_eq!(&std::fs::read(&png).unwrap()[0..4], b"\x89PNG");
}

#[test]
fn later_expect_and_material_are_left_out_without_a_claim() {
    // Both checks would pass; the material would add a mass.
    let src = "solid = box(10, 10, 10)\n\
               result = solid - cylinder(2, 10).move(5, 5, 0)\n\
               material(result, \"steel\")\n\
               expect(result, bbox=[10, 10, 10])\n";
    let f = file("claims", "m.cad", src);
    let f = f.to_str().unwrap();
    for part in ["solid", "result"] {
        let out = ok(&cad(&["eval", f, "--part", part]));
        assert!(!out.0.contains("expect ok"), "{part}: {out:?}");
        assert!(!out.1.contains("expect ok"), "{part}: {out:?}");
        assert!(!out.0.contains("mass"), "{part}: {out:?}");
        assert_eq!(cut_notes(&out).len(), 1, "{part}: {out:?}");
    }
    let whole = ok(&cad(&["eval", f]));
    assert!(whole.0.contains("expect ok"), "{whole:?}");
    assert!(cut_notes(&whole).is_empty(), "{whole:?}");
}

#[test]
fn part_result_is_the_default_part() {
    let f = file(
        "default",
        "m.cad",
        "a = box(10, 10, 10)\nresult = a.edges(\"|Z\").fillet(2)\n",
    );
    let f = f.to_str().unwrap();
    for cmd in ["inspect", "eval"] {
        let with = ok(&cad(&[cmd, f, "--part", "result"]));
        assert_eq!(with, ok(&cad(&[cmd, f])), "{cmd}");
    }
}

#[test]
fn errors_up_to_the_part_keep_their_text() {
    // `boxx` (line 2) comes before `solid`; the statement of `result` holds the error.
    let before = file(
        "errors",
        "before.cad",
        "a = box(1, 2, 3)\nb = boxx(1, 2, 3)\nsolid = a\n",
    );
    let own = file("errors", "own.cad", LATE_FAILURE);
    // Line 3 is not a statement.
    let syntax = file(
        "errors",
        "syntax.cad",
        "solid = box(1, 2, 3)\nb = solid\nc = = 3\n",
    );
    for (f, part, at) in [
        (&before, "solid", "line 2, col 5"),
        (&own, "result", "line 3, col "),
        (&syntax, "solid", "line 3, col 5"),
    ] {
        let f = f.to_str().unwrap();
        let base = fails(&cad(&["inspect", f]));
        assert!(base.contains(at), "{base}");
        assert_eq!(fails(&cad(&["inspect", f, "--part", part])), base);
        let eval = fails(&cad(&["eval", f, "--part", part]));
        assert!(eval.starts_with(&base), "eval:\n{eval}\ninspect:\n{base}");
    }
}

#[test]
fn a_name_that_is_no_part_lists_the_parts() {
    let src = "n = 5\na = box(9, 9, 9)\ns = a.faces()\nb = a.move(1, 0, 0)\n";
    let whole = file("names", "whole.cad", src);
    let failing = file("names", "failing.cad", &format!("{src}c = boxx(1)\n"));
    for f in [&whole, &failing] {
        let f = f.to_str().unwrap();
        let out = Path::new(f).with_extension("step");
        let _ = std::fs::remove_file(&out);
        for name in ["n", "s", "nope"] {
            for cmd in [
                vec!["eval", f],
                vec!["inspect", f],
                vec!["export", f, out.to_str().unwrap()],
            ] {
                let mut args = cmd.clone();
                args.extend(["--part", name]);
                let err = fails(&cad(&args));
                for w in [&format!("`{name}`"), "`a`", "`b`", "Hint:"] {
                    assert!(err.contains(w), "{args:?} lacks {w}: {err}");
                }
                assert!(!err.contains("boxx"), "{args:?}: {err}");
            }
        }
        assert!(!out.exists(), "nothing written");
    }
}

/// The lines after the error text of a failed `cad eval`.
fn after_error(src: &str, test: &str, name: &str) -> (PathBuf, String) {
    let f = file(test, name, src);
    let path = f.to_str().unwrap();
    // `inspect` prints the error alone.
    let error = fails(&cad(&["inspect", path]));
    let err = fails(&cad(&["eval", path]));
    let rest = err
        .strip_prefix(&error)
        .unwrap_or_else(|| panic!("the error text comes first:\n{err}\nnot:\n{error}"))
        .to_string();
    (f, rest)
}

#[test]
fn a_failed_eval_names_the_last_good_part() {
    let (f, rest) = after_error(LATE_FAILURE, "last_good", "late.cad");
    let line = rest.trim_end();
    assert_eq!(line.lines().count(), 1, "one line: {rest:?}");
    let want = format!("cad inspect {} --part solid", f.display());
    assert!(line.contains(&want), "{line}");
    ok(&cad(&["inspect", f.to_str().unwrap(), "--part", "solid"]));

    // The shell must read the path as one word.
    let (f, rest) = after_error(LATE_FAILURE, "last_good", "it's late.cad");
    let command = rest.trim_end().split_once("cad inspect ").unwrap().1;
    let words = Command::new("sh")
        .args(["-c", &format!("printf '%s\\n' {command}")])
        .output()
        .unwrap();
    assert_eq!(
        stdout(&words),
        format!("{}\n--part\nsolid\n", f.display()),
        "{command}"
    );
}

/// No line that cannot help: no part is finished, or `--part` would run the failing
/// statement again.
#[test]
fn a_failed_eval_names_only_a_part_it_can_show() {
    let (_, control) = after_error(LATE_FAILURE, "cannot_show", "late.cad");
    assert!(control.contains("--part solid"), "{control:?}");
    for (name, src) in [
        ("first.cad", "a = 3\nresult = boxx(1)\n"),
        (
            "again.cad",
            "body = box(9, 9, 9)\nbody = body.edges(\"|Z\").fillet(30)\nresult = body\n",
        ),
    ] {
        let (_, rest) = after_error(src, "cannot_show", name);
        assert_eq!(rest, "", "{name}");
    }
}

#[test]
fn command_help_prints_the_usage_of_that_command() {
    let all = [
        "eval", "inspect", "export", "slice", "spec", "view", "skills", "mcp",
    ];
    for cmd in all {
        for flag in ["--help", "-h"] {
            let out = ok(&cad(&[cmd, flag]));
            assert!(out.0.contains(&format!("cad {cmd}")), "{cmd}: {out:?}");
            assert!(out.0.contains("--timeout"), "{cmd}: {out:?}");
            for other in all.iter().filter(|o| **o != cmd) {
                assert!(
                    !out.0.lines().any(|l| l
                        .trim_start_matches("usage:")
                        .trim_start()
                        .trim_start_matches("cad ")
                        .starts_with(&format!("{other} "))),
                    "{cmd} shows {other}: {out:?}"
                );
            }
        }
    }
    let export = ok(&cad(&["export", "m.cad", "out.png", "--help"])).0;
    for w in ["--view", "--no-step-check", "--part", ".glb"] {
        assert!(export.contains(w), "{export}");
    }
    let skills = ok(&cad(&["skills", "--help"])).0;
    assert!(
        skills.contains("skills list") && skills.contains("skills show"),
        "{skills}"
    );
    // An unknown command stays a usage error.
    assert_eq!(cad(&["frobnicate", "--help"]).status.code(), Some(2));
}

#[test]
fn docs_name_part_for_the_three_commands() {
    let help = stdout(&cad(&["--help"]));
    for cmd in ["eval", "inspect", "export"] {
        let line = help
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("{cmd} ")))
            .unwrap_or_else(|| panic!("{cmd}: {help}"));
        assert!(line.contains("--part NAME"), "{line}");
    }
    let skill = stdout(&cad(&["skills", "show", "cadai-modeling"]));
    let line = skill
        .lines()
        .find(|l| l.contains("cad inspect"))
        .unwrap_or_else(|| panic!("{skill}"));
    for w in ["--part", "eval", "export"] {
        assert!(line.contains(w), "{line}");
    }
}

/// Review check: an `expect(mass=)` before the last good part, in a program without a
/// `material`, fails `--part` too, so no line names that part. A check after the part is cut
/// off, so the line stays.
#[test]
fn review_the_named_part_can_be_shown() {
    let fails_at_end = "c = b.edges(\"|Z\").fillet(30)\n";
    let a = "a = box(9, 9, 9)\nexpect(a, mass=1)\n";
    let b = "b = box(8, 8, 8)\n";
    for (name, src) in [
        ("no_error_line.cad", format!("{a}{b}")),
        ("late_fillet.cad", format!("{a}{b}{fails_at_end}")),
    ] {
        let (_, rest) = after_error(&src, "review_shown", name);
        assert_eq!(rest, "", "{name}");
    }
    for (name, src, part) in [
        ("after.cad", a.to_string(), "a"),
        (
            "material.cad",
            format!("{a}{b}{fails_at_end}material(c, \"steel\")\n"),
            "b",
        ),
    ] {
        let (f, rest) = after_error(&src, "review_shown", name);
        assert!(rest.contains(&format!("--part {part}")), "{name}: {rest:?}");
        ok(&cad(&["inspect", f.to_str().unwrap(), "--part", part]));
    }
}

/// Review check: a check before the part that needs a left-out `material` is reported by its
/// line as not checked.
#[test]
fn review_a_dropped_mass_check_is_reported() {
    let f = file(
        "review_dropped",
        "m.cad",
        "a = box(2, 3, 4)\nexpect(a, mass=1)\nb = box(1, 1, 1)\nmaterial(b, \"steel\")\n",
    );
    let out = ok(&cad(&["eval", f.to_str().unwrap(), "--part", "b"]));
    let all = format!("{}{}", out.0, out.1);
    assert!(
        all.lines()
            .any(|l| l.contains("line 2") && l.contains("not checked")),
        "{all}"
    );
}

/// Review check: `--timeout` before the command does not hide `--help`.
#[test]
fn review_help_after_a_timeout() {
    let want = ok(&cad(&["eval", "--help"]));
    assert_eq!(ok(&cad(&["--timeout", "60", "eval", "--help"])), want);
}
