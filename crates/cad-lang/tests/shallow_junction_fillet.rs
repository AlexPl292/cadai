//! T095 acceptance checks: a fillet must not return a broken solid that `BRepCheck_Analyzer`
//! accepts. Reproducer (ModelMania 2007 Phase 1, offset link): a 20 thick web (XZ outline
//! extruded y = -10..10) ends in a boss of radius 25, 50 long along Y. The outline's R200 arc
//! is tangent to a circle of radius 24.75 at the boss centre, so it meets the boss wall at
//! about 7.6°. R4 on all edges in one statement gave "valid" with a volume 3% low.
//!
//! A sound result passes two checks:
//! - its volume equals the volume of its STEP round-trip (export, import, same kernel) within
//!   1e-6 relative: the STEP copy keeps the 3D curves and rebuilds the face boundaries;
//! - its volume is within 1% of the edge-length estimate
//!   V_body − (1 − π/4)·r²·(L_convex − L_concave), r = 4.
//!
//! Provenance of the estimate (analytic lengths, oracle body volume):
//! - V_body: build123d, `tests/oracle/shallow_junction_body.py` (planes and cylinders only):
//!   267245.6387396683 (radius 24.75 profile), 266217.1856329403 (`T095_RB=24`).
//! - Lengths from the outline geometry (circle-circle tangency and intersection, arc length
//!   = radius × angle): per web side 40 + L50 + L200 + LR + 40 + 80, two 20 long corners at
//!   z = 0, two boss end circles 2π·25 (convex); two boss arcs on the web sides and two 20
//!   long junction lines (concave).
//!   Radius 24.75: L50 42.5888771425349, L200 107.02257902583914, LR 55.63402431465437, boss
//!   arc 66.01926805778275; L_convex 1084.650226325036, L_concave 172.0385361155655.
//!   Radius 24: L_convex 1073.1921503522085, L_concave 159.8878947321016.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const PROFILE_24_75: &str = "web_prof = polyline([[0, 0], [0, 40], arc([4.466404287400401, 60.65651619904797], [17.067666459261233, 77.62261829752858]), arc([63.23952042935038, 107.90802176978134], [115.93309121027187, 124.41357722448787]), arc([144.75, 100], [118.11795903144825, 75.32166087856208]), arc([91.34672204830426, 65.98364162287164], [80, 40]), [80, 0], [0, 0]], plane=XZ)\n";
const PROFILE_24: &str = "web_prof = polyline([[0, 0], [0, 40], arc([4.565294762957869, 60.873130096444484], [17.427502400923856, 77.93458053225552]), arc([63.64966391672016, 107.66967283994254], [116.22034189128703, 123.70051021774091]), arc([144.0, 100], [118.45322245322245, 76.04989604989605]), arc([91.41762671916194, 66.35453149956057], [80, 40]), [80, 0], [0, 0]], plane=XZ)\n";
const PROFILE_23: &str = "web_prof = polyline([[0, 0], [0, 40], arc([4.699421105335631, 61.16264519875267], [17.914302072331566, 78.34720313783541]), arc([64.1916517167552, 107.34606346618963], [116.58806125983547, 122.74551986729179]), arc([143.0, 100], [118.87871581450653, 77.02734839476813]), arc([91.50492610837438, 66.84482758620689], [80, 40]), [80, 0], [0, 0]], plane=XZ)\n";

const BODY: &str = "web = extrude(web_prof, 20, symmetric=true)\n\
    boss = cylinder(25, 50, center=true).rotate(90, X).move(120, 0, 100)\n\
    body = web + boss\n";
const ONE_STATEMENT: &str = "full = body.fillet(body.edges(), 4)\n";
const TWO_STATEMENTS: &str =
    "a = body.fillet(body.edges(created_by=boss) & body.edges(created_by=web), 4)\n\
    result = a.fillet(a.edges() - a.edges(created_by=a), 4)\n";

/// (1 − π/4)·r², r = 4: the section a round takes from (convex) or adds to (concave) an edge.
fn round_section() -> f64 {
    (1.0 - std::f64::consts::FRAC_PI_4) * 16.0
}

fn estimate_24_75() -> f64 {
    267245.6387396683 - round_section() * (1084.650226325036 - 172.0385361155655)
}

fn estimate_24() -> f64 {
    266217.1856329403 - round_section() * (1073.1921503522085 - 159.8878947321016)
}

/// Volume of the result of `src` and of its STEP round-trip.
fn volumes(src: &str, name: &str) -> (f64, f64) {
    let model = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected success: {e}"));
    let shape = model.result();
    assert!(OcctKernel.is_valid(shape).expect("validity"), "valid");
    let own = OcctKernel.metrics(shape).expect("metrics").volume;
    let path = std::env::temp_dir().join(format!("t095-{name}-{}.step", std::process::id()));
    OcctKernel.export_step(shape, &path).expect("export");
    let back = OcctKernel.import_step(&path).expect("import");
    let _ = std::fs::remove_file(&path);
    (own, OcctKernel.volume(&back).expect("volume"))
}

fn assert_sound(own: f64, step: f64, estimate: f64) {
    assert!(
        (own - step).abs() <= 1e-6 * step.abs(),
        "volume {own} differs from its STEP round-trip {step}"
    );
    assert!(
        (own - estimate).abs() <= 0.01 * estimate,
        "volume {own} is not within 1% of the edge-length estimate {estimate}"
    );
}

fn near(p: [f64; 3], q: [f64; 3], tol: f64) -> bool {
    p.iter().zip(q).all(|(a, b)| (a - b).abs() <= tol)
}

/// Points written as `(x, y, z)` in `text`.
fn points(text: &str) -> Vec<[f64; 3]> {
    text.split('(')
        .skip(1)
        .filter_map(|s| {
            let inner = s.split(')').next()?;
            let v: Vec<f64> = inner
                .split(',')
                .map(|p| p.trim().parse::<f64>())
                .collect::<Result<_, _>>()
                .ok()?;
            (v.len() == 3).then(|| [v[0], v[1], v[2]])
        })
        .collect()
}

fn check_error(e: &LangError) {
    assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
    let junctions = [
        [115.9, 10.0, 124.4],
        [115.9, -10.0, 124.4],
        [112.2, 10.0, 123.8],
        [112.2, -10.0, 123.8],
    ];
    assert!(
        points(&e.to_string())
            .iter()
            .any(|&p| junctions.iter().any(|&j| near(p, j, 0.5))),
        "names the shallow junction: {e}"
    );
    let hint = e.hint.to_lowercase();
    assert!(
        hint.contains("concave") && hint.contains("first"),
        "hint says to fillet the concave junction edges first: {e}"
    );
}

#[test]
fn one_statement_fillet_gives_no_silent_broken_solid() {
    let src = format!("{PROFILE_24_75}{BODY}{ONE_STATEMENT}");
    match eval(&OcctKernel, &src) {
        Err(e) => {
            assert_eq!((e.line, e.col), (5, 13), "position of `fillet`: {e}");
            check_error(&e);
        }
        Ok(_) => {
            let (own, step) = volumes(&src, "one");
            assert_sound(own, step, estimate_24_75());
        }
    }
}

#[test]
fn concave_junction_first_works() {
    let src = format!("{PROFILE_24_75}{BODY}{TWO_STATEMENTS}");
    let (own, step) = volumes(&src, "two");
    assert_sound(own, step, estimate_24_75());
}

#[test]
fn second_statement_gives_no_silent_broken_solid() {
    let src = format!("{PROFILE_24}{BODY}{TWO_STATEMENTS}");
    match eval(&OcctKernel, &src) {
        Err(e) => assert!(!e.hint.trim().is_empty(), "error without a hint: {e}"),
        Ok(_) => {
            let (own, step) = volumes(&src, "second");
            assert_sound(own, step, estimate_24());
        }
    }
}

#[test]
fn clear_angle_fillets_still_work() {
    let src = format!("{PROFILE_23}{BODY}{TWO_STATEMENTS}");
    let (own, step) = volumes(&src, "clear");
    assert!(
        (own - step).abs() <= 1e-6 * step.abs(),
        "volume {own} differs from its STEP round-trip {step}"
    );
}
