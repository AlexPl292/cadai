//! T025: the `cad` command line.
//!
//! Provenance of expected values: analytic.
//! - box(10, 20, 30): volume 10·20·30 = 6000, bbox 0..10 × 0..20 × 0..30.
//! - plate box(40, 20, 5) minus cylinder r 3 through it at (20, 10): top face area
//!   40·20 − π·3² = 771.726; hole wall area 2π·3·5 = 94.2478; 6 plane faces + 1 cylinder face.
//! - The language reference is the file `grammar/cad.ebnf`.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use cad_kernel::{Kernel, OcctKernel};

const BOX: &str = "result = box(10, 20, 30)\n";
const PLATE: &str = "plate = box(40, 20, 5)\n\
                     hole = cylinder(3, 5).translate([20, 10, 0])\n\
                     result = plate - hole\n";
/// Line 2, col 5: unknown function `boxx` (a function call is at its name).
const BAD: &str = "a = box(1, 2, 3)\nb = boxx(1, 2, 3)\n";

fn dir(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("cli")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn write(dir: &Path, name: &str, src: &str) -> PathBuf {
    let p = dir.join(name);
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

fn assert_ok(o: &Output) {
    assert_eq!(
        o.status.code(),
        Some(0),
        "exit code; stdout:\n{}\nstderr:\n{}",
        stdout(o),
        stderr(o)
    );
}

/// Exit code is not 0, the process did not panic, stderr names every word in `words`.
fn assert_fails_with(o: &Output, words: &[&str]) {
    let err = stderr(o);
    assert!(
        matches!(o.status.code(), Some(c) if c != 0 && c != 101),
        "expected a clean failure exit code, got {:?}; stderr:\n{err}",
        o.status.code()
    );
    assert!(!err.contains("panicked"), "must not panic:\n{err}");
    for w in words {
        assert!(err.contains(w), "stderr must contain `{w}`:\n{err}");
    }
}

#[test]
fn eval_prints_the_observation() {
    let d = dir("eval_ok");
    let f = write(&d, "box.cad", BOX);
    let o = cad(&["eval", f.to_str().unwrap()]);
    assert_ok(&o);
    let out = stdout(&o);
    for w in ["valid", "volume 6000", "bbox x 0..10 y 0..20 z 0..30"] {
        assert!(out.contains(w), "stdout must contain `{w}`:\n{out}");
    }
}

#[test]
fn eval_error_has_line_and_col_and_nonzero_exit() {
    let d = dir("eval_err");
    let f = write(&d, "bad.cad", BAD);
    let o = cad(&["eval", f.to_str().unwrap()]);
    assert_fails_with(&o, &["bad.cad", "line 2, col 5", "boxx", "Hint:"]);
    assert!(stdout(&o).is_empty(), "no observation on failure");
}

#[test]
fn eval_of_a_missing_file_is_a_clear_error() {
    let d = dir("eval_missing");
    let f = d.join("nope.cad");
    let o = cad(&["eval", f.to_str().unwrap()]);
    assert_fails_with(&o, &["nope.cad"]);
}

#[test]
fn inspect_lists_faces_and_edges_with_tags() {
    let d = dir("inspect");
    let f = write(&d, "plate.cad", PLATE);
    let o = cad(&["inspect", f.to_str().unwrap()]);
    assert_ok(&o);
    let out = stdout(&o);
    // An item line is `f<n> ...` / `e<n> ...`; the `faces N` / `edges N` headers are not items.
    let item = |l: &str, c: char| {
        l.strip_prefix(c)
            .is_some_and(|r| r.starts_with(|d: char| d.is_ascii_digit()))
    };
    let face_lines: Vec<&str> = out.lines().filter(|l| item(l, 'f')).collect();
    let edge_lines: Vec<&str> = out.lines().filter(|l| item(l, 'e')).collect();
    assert_eq!(face_lines.len(), 7, "7 face lines:\n{out}");
    assert!(
        out.lines().any(|l| l.starts_with("faces 7")),
        "faces header:\n{out}"
    );
    assert!(
        face_lines.iter().any(|l| l.contains("cylinder")
            && l.contains("tags=hole")
            && l.contains("area=94.2478")
            && l.contains("r=3")),
        "hole wall line:\n{out}"
    );
    assert!(
        face_lines.iter().any(|l| l.contains("plane")
            && l.contains("tags=plate")
            && l.contains("area=771.726")
            && l.contains("normal=(0, 0, 1)")),
        "top face line:\n{out}"
    );
    assert!(
        out.lines().any(|l| l.starts_with("edges ")),
        "edges header:\n{out}"
    );
    assert!(
        edge_lines
            .iter()
            .any(|l| l.contains("circle") && l.contains("hole") && l.contains("r=3")),
        "a circle edge of the hole:\n{out}"
    );
}

#[test]
fn inspect_error_has_line_and_col() {
    let d = dir("inspect_err");
    let f = write(&d, "bad.cad", BAD);
    assert_fails_with(&cad(&["inspect", f.to_str().unwrap()]), &["line 2, col 5"]);
}

fn export(test: &str, out_name: &str, extra: &[&str]) -> (PathBuf, Output) {
    let d = dir(test);
    let f = write(&d, "box.cad", BOX);
    let out = d.join(out_name);
    let mut args = vec!["export", f.to_str().unwrap(), out.to_str().unwrap()];
    args.extend_from_slice(extra);
    let o = cad(&args);
    (out, o)
}

#[test]
fn export_step_round_trips() {
    for name in ["box.step", "box.stp", "BOX.STEP"] {
        let (out, o) = export(&format!("export_step_{name}"), name, &[]);
        assert_ok(&o);
        let text = std::fs::read_to_string(&out).unwrap();
        assert!(text.starts_with("ISO-10303-21"), "{name}: STEP header");
        let k = OcctKernel;
        let shape = k.import_step(&out).unwrap();
        let v = k.volume(&shape).unwrap();
        assert!((v - 6000.0).abs() < 1e-6, "{name}: volume {v}");
    }
}

/// T143: a STEP export re-reads the file and says so; `--no-step-check` skips that.
#[test]
fn export_step_reports_the_round_trip_check() {
    let (out, o) = export("export_step_checked", "box.step", &[]);
    assert_ok(&o);
    let text = stdout(&o);
    assert!(text.contains("re-read"), "the check is reported:\n{text}");
    assert!(out.is_file());

    let (out, o) = export("export_step_unchecked", "box.step", &["--no-step-check"]);
    assert_ok(&o);
    let text = stdout(&o);
    assert!(text.contains("skipped"), "the skip is reported:\n{text}");
    assert!(!text.contains("re-read"), "{text}");
    assert!(out.is_file());

    // Order of the options does not matter.
    let (out, o) = export(
        "export_png_unchecked",
        "box.png",
        &["--no-step-check", "--view", "top"],
    );
    assert_ok(&o);
    assert!(out.is_file());
}

/// T239: a bore cut after a `full_round` of a sloped rib against a boss exports a STEP
/// file that re-reads with the part's volume.
#[test]
fn export_step_of_a_bore_after_a_full_round_passes_the_round_trip_check() {
    let d = dir("export_step_round_then_bore");
    let src = "plate = box(80, 30, 5)\n\
               boss = plate + cylinder(10, 25).move(60, 15, 0)\n\
               web = rib(boss, [[5, 5], [52, 5 + 47 / 3]], 4, plane=XZ.offset(-15), \
               direction=[0, -1])\n\
               rounded = web.faces(created_by=web, type=\"plane\", min_z=12).full_round()\n\
               result = rounded - cylinder(7.5, 40).move(60, 15, -5)\n";
    let f = write(&d, "r.cad", src);
    let out = d.join("r.step");
    let o = cad(&["export", f.to_str().unwrap(), out.to_str().unwrap()]);
    assert_ok(&o);
    let text = stdout(&o);
    assert!(text.contains("STEP re-read: valid"), "{text}");
}

#[test]
fn usage_names_the_step_check_option() {
    let o = cad(&["help"]);
    assert_ok(&o);
    assert!(stdout(&o).contains("--no-step-check"), "{}", stdout(&o));
}

#[test]
fn export_stl_is_a_closed_mesh_of_the_part() {
    let (out, o) = export("export_stl", "box.stl", &[]);
    assert_ok(&o);
    let bytes = std::fs::read(&out).unwrap();
    assert!(bytes.len() >= 84, "binary STL header");
    let n = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert!(n >= 12, "a box has at least 12 triangles, got {n}");
    assert_eq!(bytes.len(), 84 + 50 * n, "binary STL size");
    // Divergence theorem: volume = Σ v0 · (v1 × v2) / 6; exact for a planar box.
    let f = |o: usize| f32::from_le_bytes(bytes[o..o + 4].try_into().unwrap()) as f64;
    let mut vol = 0.0;
    for t in 0..n {
        let b = 84 + 50 * t + 12;
        let p: Vec<[f64; 3]> = (0..3)
            .map(|i| [f(b + 12 * i), f(b + 12 * i + 4), f(b + 12 * i + 8)])
            .collect();
        let c = [
            p[1][1] * p[2][2] - p[1][2] * p[2][1],
            p[1][2] * p[2][0] - p[1][0] * p[2][2],
            p[1][0] * p[2][1] - p[1][1] * p[2][0],
        ];
        vol += (p[0][0] * c[0] + p[0][1] * c[1] + p[0][2] * c[2]) / 6.0;
    }
    assert!((vol - 6000.0).abs() < 1e-2, "STL volume {vol}");
}

#[test]
fn export_glb_is_gltf_binary() {
    let (out, o) = export("export_glb", "box.glb", &[]);
    assert_ok(&o);
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(&bytes[0..4], b"glTF", "GLB magic");
    assert_eq!(
        u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
        2,
        "glTF 2"
    );
    assert_eq!(
        u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize,
        bytes.len(),
        "GLB length field"
    );
}

fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[0..8], b"\x89PNG\r\n\x1a\n", "PNG signature");
    let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let h = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (w, h)
}

#[test]
fn export_png_preview_and_sheet() {
    let (out, o) = export("export_png", "box.png", &[]);
    assert_ok(&o);
    let (w, h) = png_size(&std::fs::read(&out).unwrap());
    assert_eq!(w, h, "single view is square");
    assert!(w >= 256, "preview is at least 256 px, got {w}");

    let (out, o) = export("export_png_sheet", "sheet.png", &["--view", "sheet"]);
    assert_ok(&o);
    let (sw, sh) = png_size(&std::fs::read(&out).unwrap());
    assert_eq!((sw, sh), (2 * w, 2 * w), "four-view sheet = 2×2 cells");
}

#[test]
fn export_png_unknown_view_is_an_error() {
    let (out, o) = export("export_png_bad_view", "box.png", &["--view", "bottom"]);
    assert_fails_with(&o, &["bottom", "front", "top", "right", "iso", "sheet"]);
    assert!(!out.exists(), "no file on failure");
}

#[test]
fn export_unknown_extension_is_an_error_and_writes_nothing() {
    let (out, o) = export("export_obj", "box.obj", &[]);
    assert_fails_with(&o, &[".obj", "step", "stl", "3mf", "glb", "png"]);
    assert!(!out.exists(), "no file on failure");
}

#[test]
fn export_of_a_failing_model_writes_nothing() {
    let d = dir("export_bad");
    let f = write(&d, "bad.cad", BAD);
    let out = d.join("bad.step");
    let o = cad(&["export", f.to_str().unwrap(), out.to_str().unwrap()]);
    assert_fails_with(&o, &["line 2, col 5"]);
    assert!(!out.exists(), "no file on failure");
}

#[test]
fn spec_prints_the_language_reference() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let grammar = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../grammar/cad.ebnf"),
    )
    .unwrap();
    assert!(
        stdout(&o).contains(&grammar),
        "spec must contain grammar/cad.ebnf"
    );
}

/// T055: the reference lists the number functions and their angle unit.
#[test]
fn spec_lists_the_number_functions_in_degrees() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let out = stdout(&o);
    let line = out
        .lines()
        .find(|l| l.trim_start().starts_with("Numbers:"))
        .expect("spec has a `Numbers:` section");
    let start = out.find(line).unwrap();
    let section = &out[start..start + out[start..].find("Selectors").unwrap_or(out.len() - start)];
    for f in [
        "sin(", "cos(", "tan(", "asin(", "acos(", "atan(", "atan2(", "radians(", "degrees(",
        "round(", "floor(", "ceil(", "pow(",
    ] {
        assert!(section.contains(f), "Numbers section lacks {f}: {section}");
    }
    // The unit statement, not just the `degrees(` function name.
    assert!(section.contains("in degrees"), "{section}");
}

/// T216: the `Numbers` lines name the power operator in both spellings.
#[test]
fn spec_names_the_power_operator() {
    let o = cad(&["spec", "numbers"]);
    assert_ok(&o);
    let section = stdout(&o);
    assert!(section.trim_start().starts_with("Numbers:"), "{section}");
    for f in ["x ** y", "x ^ y"] {
        assert!(section.contains(f), "Numbers section lacks {f}: {section}");
    }
}

/// T076: the reference states that `symmetric=true` takes the total distance, half on each
/// side, with the example from the task (analytic: 30 total → z = -15..15).
#[test]
fn spec_states_the_symmetric_distance() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    assert!(
        spec.contains("extrude(rect(10, 10), 30, symmetric=true)"),
        "spec lacks the symmetric example"
    );
    assert!(spec.contains("z = -15..15"), "spec lacks the span");
    assert!(spec.contains("half on each side"), "spec lacks the rule");
    assert!(
        spec.contains("both="),
        "spec does not say that both= is not accepted"
    );
}

/// T056: the reference and the modeling skill name mirror and patterns, and the reference
/// states that pattern copies may be disjoint.
#[test]
fn spec_and_skill_describe_mirror_and_patterns() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for f in ["mirror(", "pattern_linear(", "pattern_circular("] {
        assert!(spec.contains(f), "spec lacks {f}");
        assert!(skill.contains(f), "cadai-modeling skill lacks {f}");
    }
    for alias in [
        "mirrored",
        "linear_pattern",
        "circular_pattern",
        "polar_pattern",
    ] {
        assert!(spec.contains(alias), "spec lacks the alias {alias}");
    }
    assert!(
        spec.contains("disjoint"),
        "spec must state that copies may be disjoint"
    );
}

/// T059: the reference and the modeling skill name `hull` and its aliases.
#[test]
fn spec_and_skill_describe_hull() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    assert!(spec.contains("hull("), "spec lacks hull(");
    assert!(skill.contains("hull("), "cadai-modeling skill lacks hull(");
    for alias in ["convex_hull", "belt"] {
        assert!(spec.contains(alias), "spec lacks the alias {alias}");
    }
}

/// T061: the reference and the modeling skill name the `spline` polyline item.
#[test]
fn spec_and_skill_describe_spline() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for word in ["spline(", "tangents="] {
        assert!(spec.contains(word), "spec lacks {word}");
        assert!(skill.contains(word), "cadai-modeling skill lacks {word}");
    }
}

/// T195: the card names `radius_arc` and `tangent_arc` as `polyline` items with the sign
/// rule of `r` and `large=`; `cad spec polyline` names both items.
#[test]
fn spec_and_skill_describe_radius_and_tangent_arc() {
    let o = cad(&["spec", "polyline"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for word in ["radius_arc", "tangent_arc"] {
        assert!(spec.contains(word), "cad spec polyline lacks {word}");
    }
    assert!(
        skill.lines().any(|l| l.contains("polyline(")
            && l.contains("radius_arc(")
            && l.contains("tangent_arc(")),
        "no cadai-modeling line names polyline( with radius_arc( and tangent_arc("
    );
    for word in ["r > 0 counterclockwise", "large="] {
        assert!(skill.contains(word), "cadai-modeling skill lacks {word}");
    }
}

/// T195: the card's `polyline` example with `radius_arc` gives the analytic volume.
/// The example is `polyline([[0, 0], [30, 0], radius_arc([30, 20], 10), [0, 20], [0, 0]])`:
/// a 30 × 20 rectangle plus a half disc of R10 on its right side (chord 20 = 2R,
/// counterclockwise, so it bulges to +X). Area = 30·20 + π·10²/2; volume = area × h, h = 5.
#[test]
fn card_radius_arc_example_has_the_analytic_volume() {
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    let example = skill
        .split('`')
        .skip(1)
        .step_by(2)
        .find(|s| s.starts_with("polyline(") && s.contains("radius_arc("))
        .expect("the card has a backticked `polyline(... radius_arc(...) ...)` example");
    let h = 5.0;
    let volume = (30.0 * 20.0 + std::f64::consts::PI * 10.0 * 10.0 / 2.0) * h;
    let dir = std::env::temp_dir().join(format!("cadai-t195-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("arc.cad");
    std::fs::write(
        &file,
        format!("result = extrude({example}, {h})\nexpect(result, volume={volume}, tol=1e-6)\n"),
    )
    .unwrap();
    let o = cad(&["eval", file.to_str().unwrap()]);
    let out = stdout(&o);
    assert!(
        o.status.success() && out.contains("expect ok"),
        "example `{example}` does not give volume {volume}:\n{out}{}",
        String::from_utf8_lossy(&o.stderr)
    );
}

/// T195: the drawing skill sends R arcs to `radius_arc` and tangent arcs to `tangent_arc`.
#[test]
fn drawing_skill_names_radius_and_tangent_arc() {
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-from-drawing/SKILL.md"),
    )
    .unwrap();
    for word in ["radius_arc(", "tangent_arc(", "fillet2d("] {
        assert!(
            skill.contains(word),
            "cadai-from-drawing skill lacks {word}"
        );
    }
}

/// T199: the card's rib line shows a bent free edge grown straight down and says not to
/// build a web from trimmed extrusions or lofts.
#[test]
fn card_rib_line_shows_a_bent_edge_and_no_hand_built_web() {
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    let line = skill
        .lines()
        .find(|l| l.contains("rib("))
        .expect("the card has a `rib(` line");
    for word in ["direction=[0, -1]", "tangent_arc(", "never", "loft"] {
        assert!(line.contains(word), "card rib line lacks {word}: {line}");
    }
}

/// T199: the card's bent `rib` example gives the analytic volume on a stated base part.
/// Base: `box(100, 20, 5).move(0, -10, 0)` (top z = 5, the plane XZ cuts it in the middle).
/// Expected example: `rib(part, [[0, 30], [40, 30], tangent_arc([60, 20]), [100, 20]], 3,
/// plane=XZ, direction=[0, -1])`. The tangent arc leaves [40, 30] along +X and ends at
/// [60, 20]: centre [40, 30 - R], 20² + (R - 10)² = R² → R = 25, centre [40, 5] on the base
/// top. Rib region down to z = 5: 40·25 + ∫₀²⁰ √(25² − u²) du + 40·15, where the integral is
/// 20·15/2 + 25²/2·asin(20/25). Volume = 20·100·5 + region × 3 (no draft).
#[test]
fn card_rib_example_has_the_analytic_volume() {
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    let example = skill
        .split('`')
        .skip(1)
        .step_by(2)
        .find(|s| s.starts_with("rib(part,") && s.contains("tangent_arc("))
        .expect("the card has a backticked `rib(part, ... tangent_arc(...) ...)` example");
    let region = 40.0 * 25.0
        + (20.0 * 15.0 / 2.0 + 25.0 * 25.0 / 2.0 * (20.0f64 / 25.0).asin())
        + 40.0 * 15.0;
    let volume = 100.0 * 20.0 * 5.0 + region * 3.0;
    let dir = std::env::temp_dir().join(format!("cadai-t199-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("rib.cad");
    std::fs::write(
        &file,
        format!(
            "part = box(100, 20, 5).move(0, -10, 0)\nresult = {example}\n\
             expect(result, volume={volume}, tol=1e-6)\n"
        ),
    )
    .unwrap();
    let o = cad(&["eval", file.to_str().unwrap()]);
    let out = stdout(&o);
    assert!(
        o.status.success() && out.contains("expect ok"),
        "example `{example}` does not give volume {volume}:\n{out}{}",
        String::from_utf8_lossy(&o.stderr)
    );
}

/// T199: the drawing skill sends ribs, webs and gussets to one `rib(...)`.
#[test]
fn drawing_skill_names_rib() {
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-from-drawing/SKILL.md"),
    )
    .unwrap();
    assert!(
        skill.contains("rib("),
        "cadai-from-drawing skill lacks rib("
    );
}

/// T063: the reference and the modeling skill name `loft` and its add/cut forms.
#[test]
fn spec_and_skill_describe_loft() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for word in ["loft(", "loft_add(", "loft_cut("] {
        assert!(spec.contains(word), "spec lacks {word}");
        assert!(skill.contains(word), "cadai-modeling skill lacks {word}");
    }
}

/// T068: the reference and the modeling skill name `full_round` with an example.
#[test]
fn spec_and_skill_describe_full_round() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for word in ["full_round(", ".full_round()"] {
        assert!(spec.contains(word), "spec lacks {word}");
        assert!(skill.contains(word), "cadai-modeling skill lacks {word}");
    }
}

/// T238: the `Finish:` line of the modeling skill names `full_round` of several faces.
#[test]
fn skill_finish_line_names_the_multi_face_full_round() {
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    let finish = skill
        .lines()
        .find(|l| l.starts_with("- Finish:"))
        .expect("a `Finish:` line");
    assert!(finish.contains("faces.full_round()"), "{finish}");
}

/// T070: the reference and the modeling skill show `move`, `rotate` and `mirror` of a profile.
#[test]
fn spec_and_skill_describe_profile_transforms() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for word in ["profile.move(", "profile.rotate(", "profile.mirror("] {
        assert!(spec.contains(word), "spec lacks {word}");
        assert!(skill.contains(word), "cadai-modeling skill lacks {word}");
    }
}

/// T071: the reference and the modeling skill show `group([...])` as a tool of separate solids.
#[test]
fn spec_and_skill_describe_group() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    assert!(spec.contains("group(shapes)"), "spec lacks group(shapes)");
    for word in ["compound", "tools"] {
        assert!(spec.contains(word), "spec lacks alias {word}");
    }
    assert!(
        skill.contains("group(["),
        "cadai-modeling skill lacks group(["
    );
}

/// T062: the reference and the modeling skill name `sweep`, its add/cut forms and `path3d`.
#[test]
fn spec_and_skill_describe_sweep() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for word in ["sweep(", "sweep_add(", "sweep_cut(", "path3d("] {
        assert!(spec.contains(word), "spec lacks {word}");
        assert!(skill.contains(word), "cadai-modeling skill lacks {word}");
    }
}

/// T060: the reference and the modeling skill name `slot`, `slot_center`, `regular_polygon`.
#[test]
fn spec_and_skill_describe_slot_and_regular_polygon() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for name in ["slot(", "slot_center(", "regular_polygon("] {
        assert!(spec.contains(name), "spec lacks {name}");
        assert!(skill.contains(name), "cadai-modeling skill lacks {name}");
    }
    for alias in ["slot_overall", "slot_center_to_center", "across_flats"] {
        assert!(spec.contains(alias), "spec lacks {alias}");
    }
}

/// T066: the reference and the modeling skill show selections combined with `+ - &`.
#[test]
fn spec_and_skill_describe_selection_set_ops() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for text in ["edges() - part.edges(", "selection + selection"] {
        assert!(spec.contains(text), "spec lacks {text}");
        assert!(skill.contains(text), "cadai-modeling skill lacks {text}");
    }
}

/// T058: the reference and the modeling skill name profile booleans and `fillet2d`.
#[test]
fn spec_and_skill_describe_profile_booleans_and_fillet2d() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for text in ["fillet2d(", "profile + profile"] {
        assert!(spec.contains(text), "spec lacks {text}");
        assert!(skill.contains(text), "cadai-modeling skill lacks {text}");
    }
}

/// T073: the reference states that profile `-` and `&` may give several regions.
#[test]
fn spec_states_that_profile_cut_may_give_several_regions() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    assert!(
        spec.contains("`-` and `&` may give several separate regions"),
        "spec lacks the several-region rule"
    );
}

/// T219: the reference states that profile `+` may give several regions and that `group`
/// takes profiles.
#[test]
fn spec_states_that_profile_union_and_group_may_give_several_regions() {
    let o = cad(&["spec", "profiles"]);
    assert_ok(&o);
    let spec = stdout(&o);
    assert!(
        spec.contains("`+` of profiles that do not touch"),
        "spec lacks the rule of separate profiles:\n{spec}"
    );
    assert!(
        !spec.contains("the union gives separate regions"),
        "spec still names separate regions of a union as an error:\n{spec}"
    );
    let o = cad(&["spec", "group"]);
    assert_ok(&o);
    let group = stdout(&o);
    assert!(
        group.contains("group([p1, p2]) = p1 + p2"),
        "spec of `group` lacks profiles:\n{group}"
    );
}

/// T057: the reference and the modeling skill name `outline` and `offset2d`.
#[test]
fn spec_and_skill_describe_outline_and_offset2d() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let skill = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/cadai-modeling/SKILL.md"),
    )
    .unwrap();
    for f in ["outline(", "offset2d("] {
        assert!(spec.contains(f), "spec lacks {f}");
        assert!(skill.contains(f), "cadai-modeling skill lacks {f}");
    }
    for alias in ["face_profile", "offset_2d", "offset_profile", "inset("] {
        assert!(spec.contains(alias), "spec lacks the alias {alias}");
    }
}

/// T104: the reference lists indexing `v[i]` with an example and the negative index rule.
#[test]
fn spec_lists_indexing_with_an_example() {
    let o = cad(&["spec"]);
    assert_ok(&o);
    let spec = stdout(&o);
    let line = spec
        .lines()
        .find(|l| l.trim_start().starts_with("Indexing:"))
        .expect("spec has an `Indexing:` line");
    assert!(line.contains("[0]"), "no example in {line:?}");
    assert!(spec.contains("[-1]"), "spec lacks the negative index rule");
}

#[test]
fn usage_errors_list_the_commands() {
    for args in [
        vec![],
        vec!["frobnicate"],
        vec!["eval"],
        vec!["export", "a.cad"],
    ] {
        let o = cad(&args);
        assert_fails_with(&o, &["eval", "inspect", "export", "spec", "mcp"]);
    }
}
