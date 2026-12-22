//! T096 acceptance checks: a fillet or chamfer that fails on a sliver face made by an earlier
//! fillet says so, and its hint fits.
//!
//! Model (T095 reproducer 2): a 20 thick web (XZ outline extruded y = -10..10) ends in a
//! boss of radius 25, 50 long along Y; the outline's R200 arc is tangent to a circle of radius
//! 24 at the boss centre. `a` rounds the concave boss junction with R4; its faces along the
//! two junction lines are about 0.93 and 1.34 wide. A chamfer over the other edges fails there,
//! on a part that no earlier call changed. (An R4 fillet over them works:
//! `failed_fillet_input.rs`.)
//!
//! Estimate for the follow-the-hint models (from T095, `shallow_junction_fillet.rs`):
//! V_body 266217.1856329403 (build123d, `tests/oracle/shallow_junction_body.py` with
//! `T095_RB=24`) − S·L_convex 1073.1921503522085 + (1 − π/4)·4²·L_concave 159.8878947321016
//! (analytic lengths from the outline geometry). S is the section that the convex edges lose:
//! (1 − π/4)·4² for a round of 4, 4²/2 for a chamfer of 4.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::eval;

const BODY: &str = "web_prof = polyline([[0, 0], [0, 40], arc([4.565294762957869, 60.873130096444484], [17.427502400923856, 77.93458053225552]), arc([63.64966391672016, 107.66967283994254], [116.22034189128703, 123.70051021774091]), arc([144.0, 100], [118.45322245322245, 76.04989604989605]), arc([91.41762671916194, 66.35453149956057], [80, 40]), [80, 0], [0, 0]], plane=XZ)\n\
    web = extrude(web_prof, 20, symmetric=true)\n\
    boss = cylinder(25, 50, center=true).rotate(90, X).move(120, 0, 100)\n\
    body = web + boss\n";

/// Section between a sharp edge and its R4 round.
const ROUND: f64 = (1.0 - std::f64::consts::FRAC_PI_4) * 16.0;

fn estimate(convex_section: f64) -> f64 {
    266217.1856329403 - convex_section * 1073.1921503522085 + ROUND * 159.8878947321016
}

#[test]
fn sliver_from_earlier_fillet_names_that_fillet() {
    let src = format!(
        "{BODY}a = body.fillet(body.edges(created_by=boss) & body.edges(created_by=web), 4)\n\
         result = a.chamfer(a.edges() - a.edges(created_by=a), 4)\n"
    );
    let Err(e) = eval(&OcctKernel, &src) else {
        panic!("the chamfer fails")
    };
    assert_eq!((e.line, e.col), (6, 12), "position of `chamfer`: {e}");
    assert!(
        e.message.contains("sliver face"),
        "names the sliver face: {e}"
    );
    assert!(
        e.message.contains("`a`"),
        "names the statement that made it: {e}"
    );
    assert!(
        !e.message.contains("cut wall") && !e.hint.contains("cut wall"),
        "no cut wall in this model: {e}"
    );
    assert!(
        e.hint.contains("`body`"),
        "the hint names the part `a` changes, where the way starts: {e}"
    );
}

#[test]
fn convex_edges_first_works() {
    convex_edges_first("fillet", ROUND);
}

/// The hint of the error above, followed.
#[test]
fn convex_chamfer_first_works() {
    convex_edges_first("chamfer", 8.0);
}

fn convex_edges_first(op: &str, section: f64) {
    let src = format!(
        "{BODY}a = body.{op}(body.edges() - (body.edges(created_by=boss) & body.edges(created_by=web)), 4)\n\
         result = a.fillet(a.edges(created_by=boss) & a.edges(created_by=web) - a.edges(created_by=a), 4)\n"
    );
    let model = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("expected success: {e}"));
    let shape = model.result();
    assert!(OcctKernel.is_valid(shape).expect("validity"), "valid");
    let own = OcctKernel.metrics(shape).expect("metrics").volume;
    let path = std::env::temp_dir().join(format!("t096-{op}-{}.step", std::process::id()));
    OcctKernel.export_step(shape, &path).expect("export");
    let back = OcctKernel.import_step(&path).expect("import");
    let _ = std::fs::remove_file(&path);
    let step = OcctKernel.volume(&back).expect("volume");
    assert!(
        (own - step).abs() <= 1e-6 * step.abs(),
        "volume {own} differs from its STEP round-trip {step}"
    );
    let est = estimate(section);
    assert!(
        (own - est).abs() <= 0.01 * est,
        "volume {own} is not within 1% of the edge-length estimate {est}"
    );
}
