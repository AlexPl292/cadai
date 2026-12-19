//! T135 acceptance checks: `expect(...)` and `material(...)` statements, mass in the
//! observation, and the observation budget with them.
//!
//! Provenance of expected values: analytic.
//! - `box(80, 50, 12)` minus a through cylinder r 5: V = 48000 − 300π = 47057.5222
//!   (6 digits: 47057.5); A = 11120 − 50π + 120π = 11120 + 70π = 11339.9115 (11339.9);
//!   bbox size 80 × 50 × 12.
//! - V − 48000 = −942.4778 (6 digits: −942.478), −1.963 % of 48000.
//! - V vs 47000: +57.52 = +0.122 % (fails at the default tol 0.1 %, passes at tol=0.01).
//! - Plain carbon steel (SOLIDWORKS library, cited in `bench/modelmania/*/task.md`):
//!   7800 kg/m³ = 7.8 g/cm³. Mass = V mm³ · 7.8 g/cm³ / 1000 = 367.0487 g (6 digits:
//!   367.049).
//! - `box(10, 10, 10)`: 1000 mm³ = 1 cm³, so the mass in g equals the density in g/cm³:
//!   2700 kg/m³ = 2.7 g/cm³ → 2.7 g; aluminium 6061 2700 kg/m³ → 2.7 g; AISI 1020 7900 → 7.9 g;
//!   ABS 1020 → 1.02 g (SOLIDWORKS library); PLA 1240 kg/m³ (NatureWorks Ingeo 4043D data
//!   sheet) → 1.24 g.
//! - Positions: a call at its name, a method call at its method name (parser convention);
//!   columns counted with `awk '{print index($0, "expect")}'`.
//! - Token proxy for the budget: characters / 4, as the bench token budget (T131).

use cad_kernel::{OcctKernel, OcctShape};
use cad_lang::{eval, parse, LangError, Model, Session};

const HOLED: &str =
    "plate = box(80, 50, 12)\nhole = cylinder(r=5, h=12).move(40, 25, 0)\nresult = plate - hole\n";
const CUBE: &str = "result = box(10, 10, 10)\n";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn fails(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn observe(src: &str) -> String {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(src)
        .unwrap_or_else(|e| panic!("expected success for {src:?}, got: {e}"))
}

fn mentions(text: &str, words: &[&str]) {
    let lower = text.to_lowercase();
    for w in words {
        assert!(
            lower.contains(&w.to_lowercase()),
            "{text:?} does not mention {w:?}"
        );
    }
}

fn line_with<'a>(text: &'a str, word: &str) -> &'a str {
    text.lines()
        .find(|l| l.contains(word))
        .unwrap_or_else(|| panic!("no line with `{word}` in:\n{text}"))
}

// ---- expect -------------------------------------------------------------------------------

#[test]
fn expect_is_a_statement_without_a_name() {
    let p = parse("result = box(1, 1, 1)\nexpect(result, volume=1)\nresult.expect(area=6)\n")
        .expect("bare expect statements parse");
    assert_eq!(p.statements.len(), 3);
    assert_eq!(p.statements[0].name.as_deref(), Some("result"));
    assert_eq!(p.statements[1].name, None);
    assert_eq!(p.statements[2].name, None);
}

#[test]
fn passing_expectations_are_listed_as_ok() {
    let src = format!("{HOLED}expect(result, volume=47057.5, area=11339.9, bbox=[80, 50, 12])\n");
    let m = ok(&src);
    assert!(!m.checks.is_empty(), "no checks recorded");
    assert!(m.checks.iter().all(|c| c.passed()), "all pass");
    let obs = observe(&src);
    let line = line_with(&obs, "expect ok");
    mentions(line, &["volume", "area", "bbox"]);
    assert!(!obs.contains("FAILED"), "{obs}");
}

#[test]
fn a_failed_expectation_is_a_report_line_not_an_error() {
    let src = format!("{HOLED}expect(result, volume=48000)\n");
    let m = ok(&src);
    let failed: Vec<_> = m.checks.iter().filter(|c| !c.passed()).collect();
    assert_eq!(failed.len(), 1, "one failed check");
    assert_eq!((failed[0].pos.line, failed[0].pos.col), (4, 1));
    assert!((failed[0].measured - 47057.5222).abs() < 1e-3);
    assert_eq!(failed[0].expected, 48000.0);
    let obs = observe(&src);
    let line = line_with(&obs, "FAILED");
    mentions(
        line,
        &["line 4, col 1", "volume", "47057.5", "48000", "-942.478"],
    );
    // The model is still committed: the observation shows the part.
    mentions(&obs, &["valid, 1 solid", "volume 47057.5"]);
}

#[test]
fn method_form_reports_at_the_method_name() {
    let src = format!("{HOLED}result.expect(volume=48000)\n");
    let m = ok(&src);
    let c = m
        .checks
        .iter()
        .find(|c| !c.passed())
        .expect("a failed check");
    assert_eq!((c.pos.line, c.pos.col), (4, 8));
}

#[test]
fn tolerance_is_relative_and_defaults_to_a_tenth_percent() {
    let strict = ok(&format!("{HOLED}expect(result, volume=47000)\n"));
    assert!(!strict.checks[0].passed(), "0.122 % off fails at 0.1 %");
    let loose = ok(&format!("{HOLED}expect(result, volume=47000, tol=0.01)\n"));
    assert!(loose.checks[0].passed(), "0.122 % off passes at 1 %");
}

#[test]
fn a_wrong_bbox_size_fails_with_the_measured_size() {
    let src = format!("{HOLED}expect(result, bbox=[80, 50, 15])\n");
    let m = ok(&src);
    assert!(m.checks.iter().any(|c| !c.passed()));
    let obs = observe(&src);
    let line = line_with(&obs, "FAILED");
    mentions(line, &["bbox", "12", "15"]);
}

// ---- material and mass --------------------------------------------------------------------

#[test]
fn material_by_name_shows_the_mass_in_grams() {
    let src = format!("{HOLED}material(result, \"steel\")\n");
    let m = ok(&src);
    assert_eq!(m.density, Some(7.8));
    let obs = observe(&src);
    mentions(line_with(&obs, "mass"), &["mass 367.049 g"]);
}

#[test]
fn no_material_means_no_mass_line() {
    let obs = observe(HOLED);
    assert!(!obs.contains("mass"), "{obs}");
}

#[test]
fn material_by_density_in_either_unit() {
    for stmt in [
        "material(result, density=2.7)",
        "material(result, density=2.7, unit=\"g/cm3\")",
        "material(result, density=2700, unit=\"kg/m3\")",
        "result.material(density=2.7)",
        "material(density=2.7)",
    ] {
        let src = format!("{CUBE}{stmt}\n");
        let m = ok(&src);
        let d = m.density.unwrap_or_else(|| panic!("no density for {stmt}"));
        assert!((d - 2.7).abs() < 1e-12, "{stmt}: {d}");
        mentions(&observe(&src), &["mass 2.7 g"]);
    }
}

#[test]
fn common_materials_by_name() {
    for (name, density) in [
        ("steel", 7.8),
        ("Plain Carbon Steel", 7.8),
        ("AISI 1020", 7.9),
        ("aluminium 6061", 2.7),
        ("Aluminum 6061-T6", 2.7),
        ("ABS", 1.02),
        ("PLA", 1.24),
    ] {
        let m = ok(&format!("{CUBE}material(result, \"{name}\")\n"));
        let d = m.density.unwrap_or_else(|| panic!("no density for {name}"));
        assert!((d - density).abs() < 1e-12, "{name}: {d}");
    }
}

#[test]
fn mass_expectation_uses_the_material_in_any_order() {
    for src in [
        format!("{HOLED}material(result, \"steel\")\nexpect(result, mass=367)\n"),
        format!("{HOLED}expect(result, mass=367)\nmaterial(result, \"steel\")\n"),
    ] {
        let m = ok(&src);
        assert_eq!(m.checks.len(), 1, "{src}");
        assert!(m.checks[0].passed(), "367.049 vs 367 is 0.013 %: {src}");
    }
    let m = ok(&format!(
        "{HOLED}material(result, \"steel\")\nexpect(result, mass=400)\n"
    ));
    assert!(!m.checks[0].passed());
    assert!((m.checks[0].measured - 367.0487).abs() < 1e-3);
}

// ---- errors -------------------------------------------------------------------------------

#[test]
fn mass_expectation_without_material_is_an_error() {
    let e = fails(&format!("{HOLED}expect(result, mass=367)\n"));
    assert_eq!((e.line, e.col), (4, 1), "{e}");
    mentions(&e.to_string(), &["material"]);
}

#[test]
fn expect_without_a_quantity_is_an_error() {
    let e = fails(&format!("{CUBE}expect(result)\n"));
    assert_eq!((e.line, e.col), (2, 1), "{e}");
    mentions(&e.to_string(), &["volume", "mass", "bbox"]);
}

#[test]
fn unknown_expect_keyword_suggests_the_nearest() {
    let e = fails(&format!("{CUBE}expect(result, volme=1000)\n"));
    mentions(&e.to_string(), &["volme", "volume"]);
}

#[test]
fn expect_on_a_non_shape_is_an_error() {
    let e = fails(&format!("{CUBE}w = 5\nexpect(w, volume=1)\n"));
    assert_eq!(e.line, 3, "{e}");
    mentions(&e.to_string(), &["shape"]);
}

#[test]
fn bad_bbox_and_tol_values_are_errors() {
    let e = fails(&format!("{CUBE}expect(result, bbox=[10, 10])\n"));
    mentions(&e.to_string(), &["bbox", "3"]);
    let e = fails(&format!("{CUBE}expect(result, volume=1000, tol=0)\n"));
    mentions(&e.to_string(), &["tol"]);
    let e = fails(&format!("{CUBE}expect(result, volume=1000, tol=-0.1)\n"));
    mentions(&e.to_string(), &["tol"]);
}

#[test]
fn expect_and_material_are_not_values() {
    for src in [
        format!("{CUBE}x = expect(result, volume=1000)\n"),
        format!("{CUBE}x = material(result, \"steel\")\n"),
        format!("{CUBE}x = 1 + expect(result, volume=1000)\n"),
    ] {
        let e = fails(&src);
        assert_eq!(e.line, 2, "{e}");
        mentions(&e.to_string(), &["own line"]);
    }
}

#[test]
fn other_bare_statements_still_need_a_name() {
    let e = fails("box(1, 1, 1)\n");
    mentions(&e.to_string(), &["does not assign"]);
}

#[test]
fn unknown_material_lists_the_known_names() {
    let e = fails(&format!("{CUBE}material(result, \"unobtainium\")\n"));
    // A positional argument at its first token (parser convention).
    assert_eq!((e.line, e.col), (2, 18), "{e}");
    mentions(&e.to_string(), &["unobtainium", "steel", "density="]);
}

#[test]
fn bad_material_arguments_are_errors() {
    for (stmt, word) in [
        ("material(result, density=0)", "density"),
        ("material(result, density=-1)", "density"),
        ("material(result, density=2.7, unit=\"lb/in3\")", "kg/m3"),
        ("material(result, \"steel\", density=7.85)", "density"),
        ("material(result)", "density"),
    ] {
        let e = fails(&format!("{CUBE}{stmt}\n"));
        assert_eq!(e.line, 2, "{stmt}: {e}");
        mentions(&e.to_string(), &[word]);
    }
}

#[test]
fn a_second_material_is_an_error() {
    let e = fails(&format!(
        "{CUBE}material(result, \"steel\")\nmaterial(result, \"ABS\")\n"
    ));
    assert_eq!((e.line, e.col), (3, 1), "{e}");
    mentions(&e.to_string(), &["line 2"]);
}

// ---- observation budget -------------------------------------------------------------------

#[test]
fn observation_with_mass_and_expectations_fits_the_budget() {
    let src = format!(
        "{HOLED}material(result, \"steel\")\n\
         expect(result, volume=47057.5, mass=367, bbox=[80, 50, 12])\n\
         expect(result, area=11000)\n"
    );
    let obs = observe(&src);
    mentions(
        &obs,
        &[
            "valid",
            "1 solid",
            "volume",
            "mass",
            "bbox",
            "expect ok",
            "FAILED",
        ],
    );
    let tokens = obs.chars().count().div_ceil(4);
    assert!(tokens <= 100, "{tokens} tokens:\n{obs}");
}

// ---- review checks ------------------------------------------------------------------------

#[test]
fn an_error_inside_an_expect_argument_names_no_empty_statement() {
    let e = fails(&format!(
        "{CUBE}expect(result.fillet(result.edges(), 20), volume=1000)\n"
    ));
    assert_eq!(e.line, 2, "{e}");
    assert!(!e.to_string().contains("``"), "empty statement name: {e}");
}
