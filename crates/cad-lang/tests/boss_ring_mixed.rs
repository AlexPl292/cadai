//! T264 acceptance checks: one `fillet` over a selection that mixes boss-ring edges (concave
//! circles where plate sides run tangent into a boss wall, made by the ring fallback of
//! T253) with other edges rounds them all: the other edges first, then the rings on that
//! result (ModelMania 2013, bench run 2026-12-25-0130).
//!
//! Provenance:
//! - Reproducer R (hub + plate tangent to it + a rib across the plate, all concave edges R4):
//!   the exact-tangent part with both rings 71451.09679804106 (T263's analytic value, see
//!   `boss_ring_near_tangent.rs`), plus the rib 10·35·5 = 1750, plus two straight concave R4
//!   rounds of length 35 ending flush with the plate sides, 2·35·16·(1 − π/4) =
//!   240.35405699485793 (build123d: plate box + rib box, `fillet(4)` on the two lines,
//!   +240.35405699486728). Total 73441.45085503592.
//! - R with the lines alone: 71128.59325372311 + 1750 + 240.35405699485793 =
//!   73118.94731071797; the rings alone: 71451.09679804106 + 1750 = 73201.09679804106 (both
//!   worked on the base commit b902ba9; regression guard).
//! - The 2013 case: tangent points of R80 arcs externally tangent to the bosses (arc centres
//!   at 80 + r from the boss centres), computed to full precision; no expected volume, the
//!   checks are validity and that every selected edge was rounded.
//! - Case S (R with a slot whose floor lines fail alone at R4): the error of the two lines
//!   alone on the base commit b902ba9 (fail-alone, "2 of them fail with radius 4").

use cad_kernel::{Concavity, GeomKind, Kernel, OcctKernel};
use cad_lang::{eval, LangError, Model};

const R_HEAD: &str = "hub = cylinder(17.5, 30)\n\
     outer = polyline([[0, -17.5], [100, -17.5], [100, 17.5], [0, 17.5]]) + circle(17.5)\n\
     bars = extrude(outer, 14).move(0, 0, 3)\n";

fn r(select: &str) -> String {
    format!(
        "{R_HEAD}part = hub + bars + box(10, 35, 5).move(60, -17.5, 17)\n\
         result = part.edges({select}).fillet(4)\n"
    )
}

fn s(select: &str) -> String {
    format!(
        "{R_HEAD}part = hub + bars - box(2, 35, 3).move(60, -17.5, 14)\n\
         result = part.edges({select}).fillet(4)\n"
    )
}

const FULL: [&str; 6] = [
    "[-67.61904761904762, 9.712418121129113]",
    "[-9.714285714285714, 17.482352618032404]",
    "[19.905470005501922, 1.9422316700289515]",
    "[30.614150003056622, -30.920982405539473]",
    "[13.842794910596334, -41.784462388969864]",
    "[-67.93498286718145, -9.784462388969862]",
];

const SESSION: [&str; 6] = [
    "[-67.619, 9.7124]",
    "[-9.7143, 17.4824]",
    "[19.9055, 1.9422]",
    "[30.6142, -30.921]",
    "[13.8428, -41.7845]",
    "[-67.935, -9.7845]",
];

/// The reduced 2013 part: three bosses joined by arms whose sides are R80 arcs tangent to
/// them at `p`, an open pocket in the arms, bores; every concave edge rounded R1.5.
fn mania_2013(p: [&str; 6]) -> String {
    format!(
        "outline = polyline([{}, radius_arc({}, 80), {}, radius_arc({}, 80), {}, radius_arc({}, 80)])\n\
         bosses2d = circle(20) + circle(10, at=[-70, 0]) + circle(10, at=[22, -36])\n\
         arms = extrude(outline + bosses2d, 12)\n\
         pocket = extrude(offset2d(outline + bosses2d, -3) - bosses2d, 9).move(0, 0, 3)\n\
         bores = extrude(circle(15) + circle(7.5, at=[-70, 0]) + circle(7.5, at=[22, -36]), 20)\n\
         holes = arms + extrude(bosses2d, 20) - pocket - bores\n\
         result = holes.edges(concave=true).fillet(1.5)\n",
        p[0], p[1], p[2], p[3], p[4], p[5]
    )
}

fn model(src: &str) -> Model<<OcctKernel as Kernel>::Shape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected a solid for {src:?}, got: {e}"),
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// The volume of the single valid solid of `m`.
fn solid_volume(m: &Model<<OcctKernel as Kernel>::Shape>) -> f64 {
    let k = OcctKernel;
    let s = m.result();
    assert!(k.is_valid(s).unwrap(), "valid");
    assert_eq!(k.solids(s).unwrap().len(), 1, "one solid");
    k.volume(s).unwrap()
}

fn assert_close(v: f64, expected: f64, rel: f64) {
    assert!(
        (v - expected).abs() <= rel * expected,
        "volume {v} vs {expected} (rel {})",
        (v - expected).abs() / expected
    );
}

#[test]
fn reproducer_r_rounds_rings_and_rib_in_one_fillet() {
    let m = model(&r("concave=true"));
    assert_close(solid_volume(&m), 73441.45085503592, 1e-6);
    assert!(
        m.notes
            .iter()
            .any(|n| n.contains("made as rings") && n.contains("other 2 edges were rounded first")),
        "notes: {:?}",
        m.notes
    );
}

#[test]
fn reproducer_r_lines_alone_round_as_before() {
    let m = model(&r("concave=true, type=\"line\""));
    assert_close(solid_volume(&m), 73118.94731071797, 1e-6);
}

#[test]
fn reproducer_r_rings_alone_round_as_before() {
    let m = model(&r("concave=true, type=\"circle\""));
    assert_close(solid_volume(&m), 73201.09679804106, 1e-6);
}

#[test]
fn mania_2013_full_precision_rounds_every_concave_edge() {
    let k = OcctKernel;
    let m = model(&mania_2013(FULL));
    solid_volume(&m);
    assert!(
        m.echoes
            .iter()
            .any(|e| e.short.starts_with("select fillet `result` 24 edges")),
        "echoes: {:?}",
        m.echoes
    );
    assert!(
        m.notes.iter().any(|n| n.contains("made as rings")),
        "notes: {:?}",
        m.notes
    );
    // The selected edges: every concave edge of `holes`.
    let holes = &m.parts.iter().find(|(n, _)| n == "holes").unwrap().1;
    let before = k.edges(holes).unwrap();
    let conc = k.edge_concavity(holes).unwrap();
    let selected: Vec<[f64; 3]> = (0..before.len())
        .filter(|&i| conc[i] == Some(Concavity::Concave))
        .map(|i| before[i].center)
        .collect();
    assert_eq!(selected.len(), 24);
    let out = m.result();
    let after = k.edges(out).unwrap();
    let conc = k.edge_concavity(out).unwrap();
    for (i, e) in after.iter().enumerate() {
        if conc[i] != Some(Concavity::Concave)
            || !matches!(e.kind, GeomKind::Line | GeomKind::Circle)
        {
            continue;
        }
        for c in &selected {
            let d = (0..3)
                .map(|j| (e.center[j] - c[j]).powi(2))
                .sum::<f64>()
                .sqrt();
            assert!(
                d > 1e-3,
                "a concave {:?} edge at {:?} is left where a selected edge was",
                e.kind,
                e.center
            );
        }
    }
}

#[test]
fn mania_2013_session_points_give_one_valid_solid() {
    let m = model(&mania_2013(SESSION));
    solid_volume(&m);
}

/// The error of a mixed selection whose other edges fail alone is theirs.
#[test]
fn failing_other_edges_give_their_own_error() {
    let mixed = err(&s("concave=true"));
    let alone = err(&s("concave=true, type=\"line\""));
    assert!(
        alone.message.contains("2 of them fail with radius 4"),
        "base outcome: {}",
        alone.message
    );
    assert_eq!(mixed.message, alone.message);
    assert_eq!(mixed.hint, alone.hint);
}
