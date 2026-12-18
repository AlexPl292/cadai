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

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const FLANGE: &str = "flange = cylinder(40, 14).move(0, 0, 13)\n\
    body = hub + flange\n\
    f = body.fillet(body.edges(radius=17.5, min_z=26, max_z=28), 4)\n";

const ROUNDED_VOLUME: f64 = 86157.66711518321;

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
    let src = format!("hub = cylinder(17.5, 30)\n{FLANGE}");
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
    let src = format!("hub = cylinder(17.5, 30)\n{FLANGE}");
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
            "hub = cylinder(17.5, 30)\nflange = cylinder(40, 14).move(0, 0, 13)\n\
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
    let e = err("hub = cylinder(17.5, 30)\n\
        arm = box(60, 20, 14).move(0, -10, 13)\n\
        body = hub + arm\n\
        f = body.fillet(body.edges(radius=17.5, min_z=26, max_z=28), 4)\n");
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
fn wall_wide_enough_has_no_alarm() {
    let m = metrics(&format!("hub = cylinder(17.5, 32)\n{FLANGE}"));
    assert!(m.valid, "valid solid");
}
