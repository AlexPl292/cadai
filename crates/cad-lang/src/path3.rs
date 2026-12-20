//! Open 3D sweep paths: straight lines and three-point arcs that join tangentially.

use cad_kernel::{helix_angle, PathSegment};

/// Points closer than this are the same point.
const SAME_POINT: f64 = 1e-7;
/// Largest angle (radians) between the tangents on both sides of a join.
const MAX_KINK: f64 = 1e-6;

/// Why a path cannot be swept along. `piece` indexes the path pieces.
#[derive(Debug, Clone, PartialEq)]
pub enum PathError {
    /// A point of the piece equals the point before it.
    Repeated { piece: usize },
    /// The three points of the arc piece lie on a line.
    Collinear { piece: usize },
    /// The path turns by `angle_deg` where piece `piece` ends: its end tangent `before`
    /// differs from the start tangent `after` of the next piece.
    Corner {
        piece: usize,
        at: [f64; 3],
        angle_deg: f64,
        before: [f64; 3],
        after: [f64; 3],
    },
}

pub fn sub(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [p[0] - q[0], p[1] - q[1], p[2] - q[2]]
}

pub fn dot(p: [f64; 3], q: [f64; 3]) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}

fn cross(p: [f64; 3], q: [f64; 3]) -> [f64; 3] {
    [
        p[1] * q[2] - p[2] * q[1],
        p[2] * q[0] - p[0] * q[2],
        p[0] * q[1] - p[1] * q[0],
    ]
}

pub fn norm(p: [f64; 3]) -> f64 {
    dot(p, p).sqrt()
}

fn unit(p: [f64; 3]) -> [f64; 3] {
    let n = norm(p);
    [p[0] / n, p[1] / n, p[2] / n]
}

/// Centre of the circle through `a`, `m` and `b` (not collinear).
fn circumcenter(a: [f64; 3], m: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    let (u, v) = (sub(m, a), sub(b, a));
    let w = cross(u, v);
    let (s, t) = (cross(v, w), cross(w, u));
    let (uu, vv, d) = (dot(u, u), dot(v, v), 2.0 * dot(w, w));
    [
        a[0] + (uu * s[0] + vv * t[0]) / d,
        a[1] + (uu * s[1] + vv * t[1]) / d,
        a[2] + (uu * s[2] + vv * t[2]) / d,
    ]
}

/// Radius of the arc from `from` through `through` to `to` (not collinear).
pub fn arc_radius(from: [f64; 3], through: [f64; 3], to: [f64; 3]) -> f64 {
    norm(sub(from, circumcenter(from, through, to)))
}

/// Unit tangents at the start and the end of the piece `seg` that starts at `from`, in the
/// direction of travel. The piece must be valid (see [`check`]).
pub fn tangents(from: [f64; 3], seg: &PathSegment) -> ([f64; 3], [f64; 3]) {
    match *seg {
        PathSegment::Line(to) => {
            let t = unit(sub(to, from));
            (t, t)
        }
        PathSegment::Arc { through, to } => {
            let n = cross(sub(through, from), sub(to, from));
            let c = circumcenter(from, through, to);
            (unit(cross(n, sub(from, c))), unit(cross(n, sub(to, c))))
        }
        PathSegment::Helix {
            pitch,
            height,
            radius,
            left_hand,
            ..
        } => {
            // d/dt (r cos a, r sin a, P t / 2π) with a = ±t, times 2π.
            let s = if left_hand { -1.0 } else { 1.0 };
            let c = std::f64::consts::TAU * radius;
            let at = |a: f64| unit([-s * c * a.sin(), s * c * a.cos(), pitch]);
            (at(0.0), at(helix_angle(pitch, height, left_hand)))
        }
    }
}

/// Radius of curvature of the helix of `radius` and `pitch`: (r² + c²) / r, c = P / 2π.
pub fn helix_bend_radius(pitch: f64, radius: f64) -> f64 {
    let c = pitch / std::f64::consts::TAU;
    (radius * radius + c * c) / radius
}

/// Checks the path from `start` through `segs`: no repeated points, no straight arcs, and
/// tangent joins.
pub fn check(start: [f64; 3], segs: &[PathSegment]) -> Result<(), PathError> {
    let same = |p: [f64; 3], q: [f64; 3]| norm(sub(p, q)) <= SAME_POINT;
    let mut from = start;
    for (piece, seg) in segs.iter().enumerate() {
        match *seg {
            PathSegment::Line(to) if same(to, from) => {
                return Err(PathError::Repeated { piece });
            }
            PathSegment::Arc { through, to } => {
                if same(through, from) || same(to, from) || same(to, through) {
                    return Err(PathError::Repeated { piece });
                }
                let (u, v) = (sub(through, from), sub(to, from));
                if norm(cross(u, v)) <= 1e-9 * norm(u) * norm(v) {
                    return Err(PathError::Collinear { piece });
                }
            }
            PathSegment::Line(_) | PathSegment::Helix { .. } => {}
        }
        from = seg.end();
    }
    let mut from = start;
    for (piece, pair) in segs.windows(2).enumerate() {
        let (_, before) = tangents(from, &pair[0]);
        let at = pair[0].end();
        let (after, _) = tangents(at, &pair[1]);
        let angle = norm(cross(before, after)).atan2(dot(before, after));
        if angle > MAX_KINK {
            return Err(PathError::Corner {
                piece,
                at,
                angle_deg: angle.to_degrees(),
                before,
                after,
            });
        }
        from = at;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arc_tangents_follow_the_direction_of_travel() {
        // Half circle about the origin from +X through +Y to −X.
        let seg = PathSegment::Arc {
            through: [0.0, 1.0, 0.0],
            to: [-1.0, 0.0, 0.0],
        };
        let (t0, t1) = tangents([1.0, 0.0, 0.0], &seg);
        assert!(norm(sub(t0, [0.0, 1.0, 0.0])) < 1e-12, "{t0:?}");
        assert!(norm(sub(t1, [0.0, -1.0, 0.0])) < 1e-12, "{t1:?}");
        assert!(
            (arc_radius([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]) - 1.0).abs() < 1e-12
        );
    }
}
