//! Nearly coaxial circles: two cylinder faces or circular edges of one shape with the same
//! radius whose axes are apart by more than rounding noise but less than a visible step (a
//! profile arc whose tangent points were pasted with 6 decimals, joined with a boss). Such a
//! boolean result is valid in memory, but its STEP file often re-reads invalid: the face
//! boundaries on these circles no longer close at the STEP reader's tolerance.

use crate::{GeomKind, Kernel, SubShape};

/// Smallest deviation (axis offset + radius difference), relative to the shape size, that
/// counts: below it the two circles are the same up to the rounding of exact formulas. (A
/// boss 4e-10 off a hull arc, model size 130, exports; 5e-10 off does not.)
pub const COAXIAL_MIN: f64 = 1e-12;

/// Largest deviation, relative to the shape size, that counts: the scale at which the
/// language's sliver check treats two surfaces as nearly equal. (The same boss 1e-4 off still
/// fails the STEP round trip; 1e-3 off exports.)
pub const COAXIAL_MAX: f64 = 1e-6;

/// Two nearly coaxial circles of one shape.
#[derive(Debug, Clone, PartialEq)]
pub struct NearCoaxial {
    /// Radius of the first circle.
    pub radius: f64,
    /// Distance between the two axes.
    pub offset: f64,
    /// Difference of the radii; 0 below [`COAXIAL_MIN`] of the shape size.
    pub radius_diff: f64,
    /// A point on the first circle's axis.
    pub at: [f64; 3],
}

/// What to do about a [`NearCoaxial`] pair, for an LLM reader.
pub const NEAR_COAXIAL_FIX: &str = "Give the two circles exactly the same centre and radius: \
    build the outline with `hull([circle(r1, at=c1), circle(r2, at=c2), ...], radius=R)`, or \
    compute the tangent points in the program (`sqrt`, `atan2`) instead of pasting rounded \
    numbers.";

/// The nearly coaxial pairs among `subs` (the faces and edges of one shape): cylinder faces
/// and circular edges with parallel axes whose axis offset plus radius difference lies
/// between [`COAXIAL_MIN`] and [`COAXIAL_MAX`] of the shape size. Pairs with the same
/// [`describe`] text are listed once.
pub fn near_coaxial(subs: &[SubShape]) -> Vec<NearCoaxial> {
    let Some(size) = size(subs) else {
        return Vec::new();
    };
    let circles: Vec<(f64, [f64; 3], [f64; 3])> = subs
        .iter()
        .filter(|s| matches!(s.kind, GeomKind::Cylinder | GeomKind::Circle))
        .filter_map(|s| Some((s.radius?, s.axis?, s.origin?)))
        .collect();
    let mut found: Vec<NearCoaxial> = Vec::new();
    for (n, &(ri, ai, oi)) in circles.iter().enumerate() {
        for &(rj, aj, oj) in &circles[n + 1..] {
            if norm(cross(ai, aj)) > 1e-9 {
                continue;
            }
            let v = sub(oj, oi);
            let along = dot(v, ai);
            let offset = norm([
                v[0] - along * ai[0],
                v[1] - along * ai[1],
                v[2] - along * ai[2],
            ]);
            let radius_diff = (ri - rj).abs();
            let dev = offset + radius_diff;
            if dev <= COAXIAL_MIN * size || dev > COAXIAL_MAX * size {
                continue;
            }
            let p = NearCoaxial {
                radius: ri,
                offset,
                radius_diff: if radius_diff > COAXIAL_MIN * size {
                    radius_diff
                } else {
                    0.0
                },
                at: oi,
            };
            let text = describe(&p);
            if !found.iter().any(|q| describe(q) == text) {
                found.push(p);
            }
        }
    }
    found
}

/// [`near_coaxial`] over the faces and edges of `shape`; none when they cannot be listed.
pub fn near_coaxial_in<K: Kernel>(kernel: &K, shape: &K::Shape) -> Vec<NearCoaxial> {
    let (Ok(mut subs), Ok(edges)) = (kernel.faces(shape), kernel.edges(shape)) else {
        return Vec::new();
    };
    subs.extend(edges);
    near_coaxial(&subs)
}

/// "two circles of radius 10 whose axes are 1.39e-6 apart"; the radius difference follows
/// when it is not zero. Equal pairs give equal text, so it can tell a pair already reported.
pub fn describe(p: &NearCoaxial) -> String {
    let mut s = format!(
        "two circles of radius {} whose axes are {} apart",
        num(p.radius),
        sci(p.offset)
    );
    if p.radius_diff > 0.0 {
        s.push_str(&format!(
            " and whose radii differ by {}",
            sci(p.radius_diff)
        ));
    }
    s
}

/// `v` with 3 significant digits in exponent form: "1.39e-6".
pub fn sci(v: f64) -> String {
    format!("{v:.2e}")
}

/// `v` with at most 6 decimals, trailing zeros removed.
pub fn num(v: f64) -> String {
    let s = format!("{v:.6}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".into()
    } else {
        s.into()
    }
}

/// Diagonal of the box around all of `subs`; `None` for none or a degenerate box.
fn size(subs: &[SubShape]) -> Option<f64> {
    let first = subs.first()?;
    let mut lo = first.bbox.min;
    let mut hi = first.bbox.max;
    for s in subs {
        for k in 0..3 {
            lo[k] = lo[k].min(s.bbox.min[k]);
            hi[k] = hi[k].max(s.bbox.max[k]);
        }
    }
    let d = norm(sub(hi, lo));
    (d.is_finite() && d > 0.0).then_some(d)
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
