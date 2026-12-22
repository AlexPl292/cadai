//! T226 acceptance checks: a fillet or chamfer that fails leaves the tolerances of its input as
//! they were, so one failed call does not change the result of the next one.
//!
//! Models:
//! - `NOTCH`: a box with a pocket at its corner (issue #226);
//! - `SLIVER`: the T096 web and boss, whose first round leaves faces 0.93 and 1.34 wide;
//! - `CONE`: the T222 pocket beside a hub on a cone.
//!
//! The checks compare a part with itself or with a fresh copy, so they need no expected value.
//! The volume of the sliver model comes from build123d: see [`SLIVER_R4`].

use cad_kernel::{
    set_self_check_budget, testing, GeomKind, Kernel, KernelError, OcctKernel, OcctShape,
    PathSegment, Plane, RelievedFillet,
};
use cad_lang::{eval, Model};

const K: OcctKernel = OcctKernel;

const NOTCH: &str = "pk = box(20, 8, 7).move(0, 0, 3)\nresult = box(40, 40, 10) - pk\n";

const SLIVER: &str = "web_prof = polyline([[0, 0], [0, 40], arc([4.565294762957869, 60.873130096444484], [17.427502400923856, 77.93458053225552]), arc([63.64966391672016, 107.66967283994254], [116.22034189128703, 123.70051021774091]), arc([144.0, 100], [118.45322245322245, 76.04989604989605]), arc([91.41762671916194, 66.35453149956057], [80, 40]), [80, 0], [0, 0]], plane=XZ)\n\
    web = extrude(web_prof, 20, symmetric=true)\n\
    boss = cylinder(25, 50, center=true).rotate(90, X).move(120, 0, 100)\n\
    body = web + boss\n\
    a = body.fillet(body.edges(created_by=boss) & body.edges(created_by=web), 4)\n";

const CONE: &str =
    "s = polygon([[0, 0], [40, 0], [40, 6], [11, 18], [11, 22], [0, 22]], plane=XZ)\n\
    body = revolve(s)\n\
    pk = extrude(rect(30, 8).move(0, -4) - circle(11), 20).move(0, 0, 3)\n\
    result = body - pk\n";

/// Volume of `SLIVER` with R4 on the other edges: build123d, which builds the round at exactly
/// R4 (`tests/oracle/sliver_second_fillet.py`).
const SLIVER_R4: f64 = 263118.1889;

/// The result of `src`, built anew.
fn part(src: &str) -> Model<OcctShape> {
    eval(&K, src).unwrap_or_else(|e| panic!("{e}"))
}

/// The vertical lines that the pocket `pk` made, with their centre below z = 12.
fn pocket_lines(shape: &OcctShape) -> Vec<usize> {
    let edges = K.edges(shape).unwrap();
    let picked: Vec<usize> = (0..edges.len())
        .filter(|&i| {
            let e = &edges[i];
            e.kind == GeomKind::Line
                && e.tags.iter().any(|t| t == "pk")
                && e.center[2] < 12.0
                && e.direction.is_some_and(|d| d[2].abs() > 0.999)
        })
        .collect();
    assert!(!picked.is_empty());
    picked
}

/// The edges that the round `a` did not make, without the smooth ones: what
/// `a.edges() - a.edges(created_by=a)` gives to `fillet`.
fn other_edges(shape: &OcctShape) -> Vec<usize> {
    let edges = K.edges(shape).unwrap();
    let concavity = K.edge_concavity(shape).unwrap();
    let picked: Vec<usize> = (0..edges.len())
        .filter(|&i| !edges[i].tags.iter().any(|t| t == "a") && concavity[i].is_some())
        .collect();
    assert_eq!(picked.len(), 16);
    picked
}

type Pick = fn(&OcctShape) -> Vec<usize>;

#[derive(Clone, Copy, Debug)]
enum Op {
    Fillet(f64),
    Chamfer(f64),
    /// Radius of the fillet, and of its first edge.
    Relieved(f64, f64),
}

/// What a call gives: volume, area, face count and tolerance of the result, or the error.
fn outcome(shape: &OcctShape, pick: Pick, op: Op) -> Result<[f64; 4], String> {
    let edges = pick(shape);
    let built = match op {
        Op::Fillet(r) => K.fillet(shape, &edges, r, "f"),
        Op::Chamfer(d) => K.chamfer(shape, &edges, d, "f"),
        Op::Relieved(r, less) => K
            .fillet_relieved(shape, &edges, r, &edges[..1], less, "f")
            .and_then(|out| match out {
                RelievedFillet::Done(s) => Ok(s),
                RelievedFillet::Blocked(b) => Err(KernelError {
                    op: "relieved".into(),
                    message: format!("blocked at {:?}, edges {:?}", b.point, b.edges),
                }),
            }),
    }
    .map_err(|e| e.to_string())?;
    let m = K.metrics(&built).unwrap();
    let tolerance = K.max_tolerance(&built).unwrap();
    Ok([m.volume, m.area, m.faces as f64, tolerance])
}

/// Every call of `failing` is an error and leaves the largest tolerance of the part as it was.
fn assert_input_kept(src: &str, pick: Pick, failing: &[Op]) {
    let mut wrong = Vec::new();
    for &op in failing {
        let model = part(src);
        let shape = model.result();
        let before = K.max_tolerance(shape).unwrap();
        if let Ok(got) = outcome(shape, pick, op) {
            wrong.push(format!("{op:?} must fail, got {got:?}"));
        }
        let after = K.max_tolerance(shape).unwrap();
        if after != before {
            wrong.push(format!("{op:?}: tolerance {before} before, {after} after"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Each of `calls` gives the same outcome on a fresh part and after each call of `failing`.
fn assert_same_after_failure(src: &str, pick: Pick, failing: &[Op], calls: &[Op]) {
    let mut wrong = Vec::new();
    for &call in calls {
        let fresh = outcome(part(src).result(), pick, call);
        for &first in failing {
            let model = part(src);
            let shape = model.result();
            assert!(outcome(shape, pick, first).is_err(), "{first:?} must fail");
            let after = outcome(shape, pick, call);
            if after != fresh {
                wrong.push(format!(
                    "{call:?} after {first:?}:\n  {after:?}\n  fresh part: {fresh:?}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The pocket is 8 wide, so two rounds above R4 overlap.
#[test]
fn notch_keeps_its_tolerances() {
    let failing = [
        Op::Fillet(4.5),
        Op::Fillet(5.0),
        Op::Chamfer(4.5),
        Op::Relieved(4.5, 4.455),
    ];
    assert_input_kept(NOTCH, pocket_lines, &failing);
}

/// R4 fails in OCCT on arm64 only (T233: x86_64 rounds it), so the failing fillet is R10.5:
/// the web is 20 thick and its edges on both sides are selected, so two rounds above R10 cannot
/// both fit. Without the tolerance restore, the relieved fillet leaves a tolerance of 1.5e-3
/// in the input on x86_64 (4e-4 before), and R4 one of 5.6e8 on arm64 (T226).
#[test]
fn sliver_model_keeps_its_tolerances() {
    let failing = [Op::Fillet(10.5), Op::Chamfer(4.0), Op::Relieved(4.0, 3.96)];
    assert_input_kept(SLIVER, other_edges, &failing);
}

/// The relieved fillet of this model gives a closed solid that is far too loose; R5 does not fit
/// in the pocket, which is 8 wide.
#[test]
fn cone_model_keeps_its_tolerances() {
    let failing = [
        Op::Relieved(1.0, 0.99),
        Op::Relieved(5.0, 4.95),
        Op::Fillet(5.0),
        Op::Chamfer(5.0),
    ];
    assert_input_kept(CONE, pocket_lines, &failing);
}

/// A result that is refused after the build (here by the injected face check) counts as a
/// failure too.
#[test]
fn a_refused_result_keeps_the_tolerances() {
    for op in [Op::Fillet(1.0), Op::Chamfer(1.0), Op::Relieved(1.0, 0.99)] {
        let model = part(NOTCH);
        let shape = model.result();
        let before = K.max_tolerance(shape).unwrap();
        testing::inject_unmeshable(1);
        let got = outcome(shape, pocket_lines, op);
        assert!(got.is_err(), "{op:?}: {got:?}");
        assert_eq!(K.max_tolerance(shape).unwrap(), before, "{op:?}");
    }
}

#[test]
fn notch_gives_the_same_outcome_after_a_failure() {
    let failing = [Op::Fillet(4.5), Op::Chamfer(4.5), Op::Relieved(4.5, 4.455)];
    let calls = [
        Op::Fillet(1.0),
        Op::Fillet(4.5),
        Op::Chamfer(1.0),
        Op::Relieved(1.0, 0.99),
    ];
    assert_same_after_failure(NOTCH, pocket_lines, &failing, &calls);
}

#[test]
fn sliver_model_gives_the_same_outcome_after_a_failure() {
    // R10.5: see `sliver_model_keeps_its_tolerances`.
    let failing = [Op::Fillet(10.5), Op::Relieved(4.0, 3.96)];
    let calls = [Op::Fillet(3.9996), Op::Fillet(4.0), Op::Chamfer(4.0)];
    assert_same_after_failure(SLIVER, other_edges, &failing, &calls);
}

#[test]
fn cone_model_gives_the_same_outcome_after_a_failure() {
    let failing = [Op::Relieved(1.0, 0.99), Op::Fillet(5.0)];
    let calls = [
        Op::Fillet(1.0),
        Op::Chamfer(1.0),
        Op::Relieved(1.0, 0.99),
        Op::Fillet(5.0),
    ];
    assert_same_after_failure(CONE, pocket_lines, &failing, &calls);
}

/// T096's second statement. The retry at R4 · (1 − 1e-4) changes the volume by 2.6e-6 (the
/// same script at R3.9996: 263118.8772), so the limit is 1e-5.
#[test]
fn second_round_of_the_sliver_model_has_the_oracle_volume() {
    let src = format!("{SLIVER}result = a.fillet(a.edges() - a.edges(created_by=a), 4)\n");
    let model = part(&src);
    let shape = model.result();
    let m = K.metrics(shape).unwrap();
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert!(
        (m.volume - SLIVER_R4).abs() <= 1e-5 * SLIVER_R4,
        "volume {}, build123d {SLIVER_R4}",
        m.volume
    );
    assert!(!testing::self_intersects(shape).unwrap());
}

/// T233: on x86_64, OCCT rounds the other edges of the sliver model at R4 and R5 but leaves two
/// strip faces in each result (1.7e-5 and 4.1e-5 wide, area below 1e-9, folded onto
/// themselves), which the self-interference check reports; on arm64 R4 fails. A result must
/// have no face narrower than 1e-6 of the part size (2·area/perimeter), cross nowhere, and
/// keep a tag on every face. An error is also an answer.
#[test]
fn a_round_of_the_sliver_model_leaves_no_strip_face() {
    for r in [4.0, 5.0] {
        let model = part(SLIVER);
        let shape = model.result();
        let Ok(out) = K.fillet(shape, &other_edges(shape), r, "f") else {
            continue;
        };
        let m = K.metrics(&out).unwrap();
        assert!(m.valid, "R{r}");
        assert_eq!(m.solids, 1, "R{r}");
        let size = (0..3)
            .map(|i| (m.bbox.max[i] - m.bbox.min[i]).powi(2))
            .sum::<f64>()
            .sqrt();
        let faces = K.faces(&out).unwrap();
        let edges = K.edges(&out).unwrap();
        for (i, face) in faces.iter().enumerate() {
            let perimeter: f64 = K
                .face_edges(&out, i)
                .unwrap()
                .iter()
                .map(|&e| edges[e].size)
                .sum();
            let width = 2.0 * face.size / perimeter;
            assert!(
                width >= 1e-6 * size,
                "R{r}: face {i} ({:?} at {:?}) is {width} wide",
                face.kind,
                face.center
            );
            assert!(!face.tags.is_empty(), "R{r}: face {i} has no tag");
        }
        assert!(!testing::self_intersects(&out).unwrap(), "R{r}");
    }
}

/// `testing::self_intersects` sees a crossing: a tube of radius 2 whose last leg runs back
/// along its first leg (both on the line x = 0), swept with its own check switched off.
#[test]
fn the_crossing_check_sees_a_crossing() {
    let xy = Plane {
        origin: [0.0; 3],
        x_dir: [1.0, 0.0, 0.0],
        normal: [0.0, 0.0, 1.0],
    };
    let disk = K.make_circle_profile(&xy, [0.0, 0.0], 2.0).unwrap();
    let path = [
        [0.0, 0.0, 20.0],
        [20.0, 0.0, 20.0],
        [20.0, 0.0, 10.0],
        [-20.0, 0.0, 10.0],
    ]
    .map(PathSegment::Line);
    set_self_check_budget(Some(0.0));
    let tube = K.sweep(&disk, [0.0; 3], &path);
    set_self_check_budget(None);
    assert!(testing::self_intersects(&tube.unwrap()).unwrap());
}
