//! T088 acceptance checks: a fillet whose edges end on a narrow overhang ledge (a tang
//! standing on a turned shoulder, reaching past the shoulder rim at its corners) names the
//! ledge, its width, and the way that works: round the tang before the union.
//!
//! Reproducer (ModelMania 2016 Phase 1 clevis): the hull of circle R20 at (0, 0) and circle
//! R14 at (0, 44) on XZ. `lower` turns its x >= 0 half below z = 26 about Z; `tang` is its
//! part above z = 26, 12 thick. At z = 26 the shoulder radius is 16.61 and the tang corner
//! (x 16.61, y 6) lies sqrt(16.61² + 6²) - 16.61 = 1.05 past the rim: the ledge under
//! the tang is at most 1.12 wide along y = 6 (area 2.21), its centre near
//! (±16.28, ±4.51, 26) (`cad inspect`).
//!
//! Provenance of the volume of the way that works (tang outline rounded R2 on the tang,
//! then the union): build123d, the same construction
//! (`tests/oracle/overhang_ledge_rounded.py`, `oracle/measure.py` Gauss-Kronrod:
//! 54673.39368429736). The oracle draws the outline from the exact tangent points: its
//! turned body (44472.177968) and unrounded tang (10336.743772) equal the analytic sphere
//! cap + frustum and 12 × hull area to 1e-11. build123d `make_hull` puts the tangent
//! points about 0.03 off (54672.99365, 7e-6 low).

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const CLEVIS: &str = "outline = hull([circle(20, plane=XZ), circle(14, at=[0, 44], plane=XZ)])\n\
    half = outline & rect(30, 46, plane=plane([0, 0, -20], normal=[0, -1, 0]))\n\
    lower = revolve(half)\n\
    upper = outline & rect(60, 40, plane=plane([-30, 0, 26], normal=[0, -1, 0]))\n";

const ROUNDED_VOLUME: f64 = 54673.39368429736;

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
fn overhang_ledge_is_named_with_its_width() {
    let e = err(&format!(
        "{CLEVIS}tang = extrude(upper, 12, symmetric=true)\n\
         body = lower + tang\n\
         f = body.fillet(body.edges(\"#Y\", min_z=27), 2)\n"
    ));
    // `fillet` starts at column 10 of line 7 (counted with awk).
    assert_eq!((e.line, e.col), (7, 10), "{e}");
    // T201: lists of more than 2 items follow the hint.
    let text = e.to_string();
    let msg = &text;
    assert!(
        points(msg).iter().any(|p| (p[0].abs() - 16.3).abs() <= 0.3
            && (p[1].abs() - 4.5).abs() <= 0.5
            && (p[2] - 26.0).abs() <= 0.1),
        "names the ledge near (±16.3, ±4.5, 26): {e}"
    );
    // The first `<number> wide`: the hint also says "a shoulder wide enough".
    let width = msg
        .match_indices(" wide")
        .find_map(|(at, _)| numbers(msg[..at].rsplit(' ').next()?).first().copied())
        .unwrap_or_else(|| panic!("gives the ledge width as `<number> wide`: {e}"));
    assert!(
        (0.9..=1.3).contains(&width),
        "ledge width {width} is between 0.9 and 1.3: {e}"
    );
    assert!(
        msg.contains("narrower than the radius 2"),
        "says the ledge is narrower than the radius: {e}"
    );
    assert!(
        e.hint.contains("`tang`") && e.hint.contains("before"),
        "the hint says to round the edges of `tang` before the union: {e}"
    );
}

#[test]
fn rounding_the_tang_before_the_union_works() {
    let m = metrics(&format!(
        "{CLEVIS}tang0 = extrude(upper, 12, symmetric=true)\n\
         tang = tang0.fillet(tang0.edges(\"#Y\", min_z=27), 2)\n\
         f = lower + tang\n"
    ));
    assert!(m.valid, "valid solid");
    assert_eq!(m.solids, 1);
    let rel = (m.volume - ROUNDED_VOLUME).abs() / ROUNDED_VOLUME;
    assert!(
        rel <= 1e-6,
        "volume {} vs build123d {ROUNDED_VOLUME} (rel {rel:e})",
        m.volume
    );
}

#[test]
fn a_shoulder_that_covers_the_tang_needs_no_hint() {
    let m = metrics(&format!(
        "{CLEVIS}tang = extrude(upper, 12, symmetric=true)\n\
         body = lower + cylinder(18, 4).move(0, 0, 22) + tang\n\
         f = body.fillet(body.edges(\"#Y\", min_z=27), 2)\n"
    ));
    assert!(m.valid, "valid solid");
    assert_eq!(m.solids, 1);
}

/// Review finding: a thin plate whose end faces are narrower than the radius has no
/// overhang. The base commit gave the plain "these fail with radius 2" message there; the
/// ledge message and its "round it before the union" hint must not appear.
#[test]
fn a_thin_plate_gets_no_overhang_hint() {
    let e = err("p = box(40, 20, 1.5)\nf = p.fillet(p.edges(\"|X\", min_z=1), 2)\n");
    // `fillet` starts at column 7 of line 2 (counted with awk).
    assert_eq!((e.line, e.col), (2, 7), "{e}");
    assert!(e.message.contains("fail with radius 2"), "{e}");
    assert!(
        !e.message.contains("overhang") && !e.hint.contains("before it joins"),
        "no overhang ledge hint for a plain plate: {e}"
    );
}
