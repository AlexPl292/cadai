//! T276: the skill cards name `hull(items, radius=r)` for bosses joined by tangent arcs, and
//! the example of the modeling card builds a part that exports a valid STEP.
//!
//! Provenance of expected values: the acceptance criteria of T276 (a valid single solid, a
//! STEP file that re-reads valid). No number comes from cadai's output.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn card(name: &str) -> String {
    std::fs::read_to_string(root().join("skills").join(name).join("SKILL.md"))
        .unwrap_or_else(|e| panic!("read skill {name}: {e}"))
}

/// The first `hull([...], radius=...)` call in `text`, as written.
fn hull_radius_example(text: &str) -> Option<String> {
    let mut rest = text;
    while let Some(i) = rest.find("hull([") {
        let call = &rest[i..];
        let mut depth = 0;
        for (k, c) in call.char_indices() {
            match c {
                '(' | '[' => depth += 1,
                ')' | ']' => {
                    depth -= 1;
                    if depth == 0 {
                        let s = &call[..=k];
                        if s.contains("radius=") {
                            return Some(s.to_string());
                        }
                        break;
                    }
                }
                _ => {}
            }
        }
        rest = &call[1..];
    }
    None
}

/// Radius and centre of every `circle(r)` / `circle(r, at=[x, y])` in `call`.
fn circles(call: &str) -> Vec<(f64, f64, f64)> {
    call.split("circle(")
        .skip(1)
        .map(|c| {
            let args = c.split(')').next().unwrap();
            let num = |s: &str| -> f64 {
                s.trim()
                    .parse()
                    .unwrap_or_else(|e| panic!("number {s:?} in {call}: {e}"))
            };
            let (r, at) = args.split_once(',').unwrap_or((args, ""));
            let (x, y) = match at.split_once('[') {
                Some((_, xy)) => {
                    let xy = xy.trim_end_matches(']');
                    let (x, y) = xy.split_once(',').expect("at=[x, y]");
                    (num(x), num(y))
                }
                None => (0.0, 0.0),
            };
            (num(r), x, y)
        })
        .collect()
}

#[test]
fn modeling_card_hull_entry_names_radius_with_a_bosses_example() {
    let card = card("cadai-modeling");
    let line = card
        .lines()
        .find(|l| l.contains("Profiles ("))
        .expect("the profiles line of the modeling card");
    let ex = hull_radius_example(line)
        .unwrap_or_else(|| panic!("no `hull([...], radius=...)` on the profiles line:\n{line}"));
    assert!(
        circles(&ex).len() >= 2,
        "the example joins at least two bosses: {ex}"
    );
}

#[test]
fn modeling_card_hull_radius_example_exports_a_valid_step() {
    let card = card("cadai-modeling");
    let ex = hull_radius_example(&card).expect("a `hull([...], radius=...)` example in the card");
    let bosses: Vec<String> = circles(&ex)
        .iter()
        .map(|(r, x, y)| format!("cylinder({r}, 20).move({x}, {y}, 0)"))
        .collect();
    let program = format!(
        "outline = {ex}\nresult = extrude(outline, 12) + {}\n",
        bosses.join(" + ")
    );
    let dir = std::env::temp_dir().join(format!("cadai-t276-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let model = dir.join("m.cad");
    let step = dir.join("m.step");
    std::fs::write(&model, &program).unwrap();
    let cad = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_cad"))
            .args(args)
            .output()
            .expect("run cad")
    };
    let o = cad(&["eval", model.to_str().unwrap()]);
    let out = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{program}\n{out}");
    assert!(out.contains("valid, 1 solid"), "{program}\n{out}");
    let o = cad(&["export", model.to_str().unwrap(), step.to_str().unwrap()]);
    let out = String::from_utf8_lossy(&o.stdout).into_owned() + &String::from_utf8_lossy(&o.stderr);
    assert!(o.status.success(), "{program}\n{out}");
    assert!(out.contains("STEP re-read: valid"), "{program}\n{out}");
}

#[test]
fn drawing_card_arcs_step_names_hull_radius_and_computed_tangent_points() {
    let card = card("cadai-from-drawing");
    let step = card
        .lines()
        .find(|l| l.contains("Arcs in a profile"))
        .expect("the arcs step of the drawing card");
    assert!(
        step.contains("tangent to two circles"),
        "the arcs step names an arc tangent to two circles:\n{step}"
    );
    assert!(
        hull_radius_example(step).is_some() || step.contains("radius=R)"),
        "the arcs step names `hull([...], radius=R)`:\n{step}"
    );
    for word in ["sqrt", "atan2", "full precision"] {
        assert!(step.contains(word), "the arcs step names `{word}`:\n{step}");
    }
}
