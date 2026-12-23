//! T094 acceptance checks: a fillet whose round must climb a side face narrower than the
//! radius (a web joining a hub 3 below the hub top, R4 junction fillet) names that face, its
//! width and the ways that work: a smaller radius, or a taller hub cut back after the round.
//!
//! Reproducer (ModelMania 2008 Phase 1 hub junction): hub Ø35 × 30, flange R40 at
//! z 13..27. The hub wall above the flange is a cylinder face z 27..30, 3 wide across the
//! junction edge (analytic: 30 − 27).
//!
//! Provenance of the volume of the way that works (hub 34 high, R4 round, cut back to
//! z = 30): Pappus. Hub π·17.5²·30 + flange π(40² − 17.5²)·14 + 2π∫r dA over the round's
//! section S = {r ∈ [17.5, 21.5], z ∈ [27, 30], (r − 21.5)² + (z − 31)² ≥ 16}:
//! ∫r dA = 247.5 − 21.5·(4π − √15/2 − 8·asin(1/4)) = 62.418606647445046 (midpoint rule
//! 2000² agrees to 7e-6), V = 86157.66711518321.
//!
//! T249: when the far edge of that wall borders a plane face (the hub top) and the part has
//! no material beyond that plane there, `fillet` makes the round anyway: it rounds a part
//! that reaches past the plane and cuts the round flush with it (the same geometry as the
//! taller hub cut back). The error stays for a hub whose top is capped by an overhanging disk
//! (`CAPPED_HUB`): the face beyond the wall's far edge is the disk's underside, which faces
//! the round, so there is no top plane to cut back to.

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError, Session};

const FLANGE: &str = "flange = cylinder(40, 14).move(0, 0, 13)\n\
    body = hub + flange\n\
    f = body.fillet(body.edges(radius=17.5, min_z=26, max_z=28), 4)\n";

/// The hub with a disk R30 × 3 on top: the wall z 27..30 above the junction is still 3 wide.
const CAPPED_HUB: &str = "hub = cylinder(17.5, 30) + cylinder(30, 3).move(0, 0, 30)\n";

const ROUNDED_VOLUME: f64 = 86157.66711518321;

/// The straight arm on the plain hub, the junction arcs at z = 27 rounded R4.
const ARM: &str = "hub = cylinder(17.5, 30)\n\
    arm = box(60, 20, 14).move(0, -10, 13)\n\
    body = hub + arm\n\
    f = body.fillet(body.edges(radius=17.5, min_z=26, max_z=28), 4)\n";

/// Volume of `ARM` without the round: hub π·17.5²·30 + arm 60·20·14 − the arm inside the hub,
/// 14 · ∫_{-10}^{10} √(17.5² − y²) dy = 14 · (10·√(17.5² − 10²) + 17.5²·asin(10/17.5)).
fn arm_unrounded_volume() -> f64 {
    let r: f64 = 17.5;
    let inside = 10.0 * (r * r - 100.0).sqrt() + r * r * (10.0 / r).asin();
    std::f64::consts::PI * r * r * 30.0 + 60.0 * 20.0 * 14.0 - 14.0 * inside
}

/// The full R4 ring around the hub cut flush at z = 30 (Pappus, ∫r dA from the module doc).
const FULL_RING: f64 = 2.0 * std::f64::consts::PI * 62.418606647445046;

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).expect("metrics"),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

/// Numbers in `text`, in order (a `-` right before a digit is the sign).
fn numbers(text: &str) -> Vec<f64> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in text.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_digit() || c == '.' || (c == '-' && cur.is_empty()) {
            cur.push(c);
        } else {
            if let Ok(v) = cur.trim_end_matches('.').parse::<f64>() {
                out.push(v);
            }
            cur.clear();
        }
    }
    out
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

#[test]
fn junction_fillet_names_the_narrow_wall_above_it() {
    let src = format!("{CAPPED_HUB}{FLANGE}");
    let e = err(&src);
    assert_eq!((e.line, e.col), (4, 10), "position of `fillet`: {e}");
    assert!(e.message.contains("cylinder"), "names the face type: {e}");
    assert!(
        points(&e.message)
            .iter()
            .any(|p| (27.0..=30.0).contains(&p[2])),
        "names a point on the hub wall z 27..30: {e}"
    );
    assert!(
        numbers(&e.message).iter().any(|v| (v - 3.0).abs() <= 0.01),
        "gives the width 3: {e}"
    );
    assert!(
        e.message.contains("narrower than"),
        "says the face is narrower than the radius: {e}"
    );
    assert!(
        numbers(&e.message).contains(&4.0),
        "names the radius 4: {e}"
    );
}

#[test]
fn hint_names_the_hub_a_working_radius_and_the_cut_back() {
    let src = format!("{CAPPED_HUB}{FLANGE}");
    let e = err(&src);
    assert!(e.hint.contains("`hub`"), "names the maker `hub`: {e}");
    assert!(e.hint.contains("cut"), "says to cut it back: {e}");
    let small: Vec<f64> = numbers(&e.hint)
        .into_iter()
        .filter(|&v| v > 0.0 && v < 3.0)
        .collect();
    assert!(!small.is_empty(), "gives a radius below 3: {e}");
    let works = small.iter().any(|r| {
        let try_src = format!(
            "{CAPPED_HUB}flange = cylinder(40, 14).move(0, 0, 13)\n\
             body = hub + flange\n\
             f = body.fillet(body.edges(radius=17.5, min_z=26, max_z=28), {r})\n"
        );
        eval(&OcctKernel, &try_src).is_ok()
    });
    assert!(works, "a radius below 3 from the hint works: {e}");
}

#[test]
fn taller_hub_cut_back_after_the_round_works() {
    let src =
        format!("hub = cylinder(17.5, 34)\n{FLANGE}result = f - cylinder(30, 10).move(0, 0, 30)\n");
    let m = metrics(&src);
    assert!(m.valid, "valid solid");
    let rel = (m.volume - ROUNDED_VOLUME).abs() / ROUNDED_VOLUME;
    assert!(
        rel <= 1e-6,
        "volume {} vs analytic {ROUNDED_VOLUME} (rel {rel:e})",
        m.volume
    );
}

#[test]
fn straight_arm_gives_the_same_width() {
    let e = err(&format!(
        "{CAPPED_HUB}arm = box(60, 20, 14).move(0, -10, 13)\n\
         body = hub + arm\n\
         f = body.fillet(body.edges(radius=17.5, min_z=26, max_z=28), 4)\n"
    ));
    assert!(
        numbers(&e.message).iter().any(|v| (v - 3.0).abs() <= 0.01),
        "gives the width 3: {e}"
    );
    assert!(
        e.message.contains("narrower than"),
        "says the face is narrower than the radius: {e}"
    );
}

#[test]
fn junction_round_over_the_short_wall_is_cut_flush_with_the_hub_top() {
    let m = metrics(&format!("hub = cylinder(17.5, 30)\n{FLANGE}"));
    assert!(m.valid, "valid solid");
    assert!(
        (m.bbox.max[2] - 30.0).abs() <= 1e-6,
        "max z {} is the hub top 30",
        m.bbox.max[2]
    );
    let rel = (m.volume - ROUNDED_VOLUME).abs() / ROUNDED_VOLUME;
    assert!(
        rel <= 1e-6,
        "volume {} vs analytic {ROUNDED_VOLUME} (rel {rel:e})",
        m.volume
    );
}

#[test]
fn straight_arm_junction_round_is_cut_flush_with_the_hub_top() {
    let m = metrics(ARM);
    assert!(m.valid, "valid solid");
    assert!(
        (m.bbox.max[2] - 30.0).abs() <= 1e-6,
        "max z {} is the hub top 30",
        m.bbox.max[2]
    );
    let low = arm_unrounded_volume();
    assert!((low - 41044.932658990394).abs() < 1e-6, "formula {low}");
    let high = low + FULL_RING;
    assert!(
        m.volume > low && m.volume < high,
        "volume {} outside ({low}, {high})",
        m.volume
    );
}

#[test]
fn the_observation_notes_the_cut_at_the_hub_top() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let src = format!("hub = cylinder(17.5, 30)\n{FLANGE}");
    let obs = s.eval(&src).unwrap_or_else(|e| panic!("{e}"));
    let lines: Vec<&str> = obs.lines().filter(|l| l.contains("flush")).collect();
    assert_eq!(lines.len(), 1, "one note line: {obs}");
    let note = lines[0];
    assert!(note.contains("`f`"), "names the statement: {note}");
    assert!(note.contains("plane"), "names the cap's face kind: {note}");
    assert!(
        note.contains("z = 30"),
        "names the cap's plane height: {note}"
    );
    assert!(note.contains("cut"), "says the round was cut there: {note}");
}

#[test]
fn material_beyond_the_hub_top_is_not_cut_away() {
    // A post R2 at x = 24 (r 22..26 from the hub axis) up to z = 40, beside the round's
    // overflow ring (r 17.5..21.5): a cut flush with the hub top must keep it.
    let src = "hub = cylinder(17.5, 30)\n\
        flange = cylinder(40, 14).move(0, 0, 13)\n\
        post = cylinder(2, 40).move(24, 0, 0)\n\
        body = hub + flange + post\n\
        f = body.fillet(body.edges(radius=17.5, min_z=26, max_z=28), 4)\n";
    let body = format!("{}result = body\n", &src[..src.find("f = ").unwrap()]);
    let before = metrics(&body);
    if let Ok(m) = eval(&OcctKernel, src) {
        let m = OcctKernel.metrics(m.result()).expect("metrics");
        assert!(m.valid, "valid solid");
        assert!(
            (m.bbox.max[2] - 40.0).abs() <= 1e-6,
            "the post top z = 40 stays: max z {}",
            m.bbox.max[2]
        );
        assert!(
            m.volume > before.volume,
            "the concave round only adds material: {} vs {}",
            m.volume,
            before.volume
        );
    }
}

#[test]
fn skill_and_spec_say_the_round_is_cut_flush() {
    let skill = include_str!("../../../skills/cadai-modeling/references/fillets.md");
    let spec = include_str!("../../../grammar/cad.ebnf");
    for (name, text) in [("fillets.md", skill), ("cad.ebnf", spec)] {
        let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            flat.contains("cut flush with"),
            "{name} says a concave round over a short wall is cut flush with its top plane"
        );
    }
}

#[test]
fn wall_wide_enough_has_no_alarm() {
    let m = metrics(&format!("hub = cylinder(17.5, 32)\n{FLANGE}"));
    assert!(m.valid, "valid solid");
}
