//! Convex hull of disks and points in plane coordinates: the outline made of circle arcs and
//! the lines tangent to them.

use std::f64::consts::{PI, TAU};

use cad_kernel::Segment;

/// A disk in plane coordinates; a point is a disk of radius 0.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Disk {
    pub center: [f64; 2],
    pub r: f64,
}

/// Outline of a hull.
#[derive(Debug)]
pub(crate) enum Hull {
    /// One disk holds all the others.
    Circle(Disk),
    /// Closed path: start point and the pieces back to it.
    Path([f64; 2], Vec<Segment>),
}

#[derive(Debug)]
pub(crate) enum HullError {
    /// Only points, and they are all on one line (or there is one).
    NoArea,
    /// The boundary walk did not close (numerical trouble, e.g. near-equal tangents).
    Open,
}

/// Turns closer than this (radians) are equal.
const ANGLE_EPS: f64 = 1e-9;

fn sub(p: [f64; 2], q: [f64; 2]) -> [f64; 2] {
    [p[0] - q[0], p[1] - q[1]]
}

fn dot(p: [f64; 2], q: [f64; 2]) -> f64 {
    p[0] * q[0] + p[1] * q[1]
}

fn len(p: [f64; 2]) -> f64 {
    dot(p, p).sqrt()
}

fn on_circle(d: &Disk, angle: f64) -> [f64; 2] {
    [
        d.center[0] + d.r * angle.cos(),
        d.center[1] + d.r * angle.sin(),
    ]
}

/// One hull edge: the line from disk `from` to disk `to`, tangent to both, with the hull on
/// its left.
#[derive(Debug, Clone, Copy)]
struct Edge {
    from: usize,
    to: usize,
    /// Outward unit normal (to the right of the travel direction).
    normal: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
}

/// The outer tangent from `a` to `b` with both disks on its left, if the disks are apart.
fn tangent(a: &Disk, b: &Disk) -> Option<([f64; 2], [f64; 2], [f64; 2])> {
    let c = sub(b.center, a.center);
    let d = len(c);
    if d == 0.0 {
        return None;
    }
    let s = (a.r - b.r) / d;
    if s.abs() >= 1.0 {
        return None;
    }
    let u = [c[0] / d, c[1] / d];
    let right = [u[1], -u[0]];
    let t = (1.0 - s * s).sqrt();
    let n = [s * u[0] + t * right[0], s * u[1] + t * right[1]];
    let start = [a.center[0] + a.r * n[0], a.center[1] + a.r * n[1]];
    let end = [b.center[0] + b.r * n[0], b.center[1] + b.r * n[1]];
    Some((n, start, end))
}

/// Convex hull of `items` (at least one). Disks inside another disk add nothing.
pub(crate) fn hull(items: &[Disk]) -> Result<Hull, HullError> {
    let scale = items
        .iter()
        .map(|d| d.center[0].abs().max(d.center[1].abs()) + d.r)
        .fold(1.0, f64::max);
    let eps = 1e-9 * scale;

    // `m` holds `k`.
    let holds = |m: &Disk, k: &Disk| len(sub(k.center, m.center)) + k.r <= m.r + eps;
    let disks: Vec<Disk> = items
        .iter()
        .enumerate()
        .filter(|(k, dk)| {
            !items
                .iter()
                .enumerate()
                .any(|(m, dm)| m != *k && holds(dm, dk) && (m < *k || !holds(dk, dm)))
        })
        .map(|(_, d)| *d)
        .collect();

    if disks.iter().all(|d| d.r <= eps) {
        // Only points: they need an area.
        let a = disks[0].center;
        let far = disks
            .iter()
            .map(|d| d.center)
            .max_by(|p, q| len(sub(*p, a)).total_cmp(&len(sub(*q, a))))
            .unwrap_or(a);
        let ab = sub(far, a);
        let l = len(ab);
        let off_line = disks.iter().any(|d| {
            let ac = sub(d.center, a);
            (ab[0] * ac[1] - ab[1] * ac[0]).abs() > eps * l.max(1.0)
        });
        if l <= eps || !off_line {
            return Err(HullError::NoArea);
        }
    }
    if disks.len() == 1 {
        return Ok(Hull::Circle(disks[0]));
    }

    // Gift wrapping. The disk with the smallest x − r is on the hull; at its leftmost point
    // the boundary (counter-clockwise) runs in direction −Y.
    let n = disks.len();
    let first = (0..n)
        .min_by(|&i, &j| {
            (disks[i].center[0] - disks[i].r).total_cmp(&(disks[j].center[0] - disks[j].r))
        })
        .unwrap_or(0);
    let mut heading = -PI / 2.0;
    let mut cur = first;
    let mut edges: Vec<Edge> = Vec::new();
    for _ in 0..=2 * n + 2 {
        let mut best: Option<(f64, f64, Edge)> = None;
        for j in (0..n).filter(|&j| j != cur) {
            let Some((normal, start, end)) = tangent(&disks[cur], &disks[j]) else {
                continue;
            };
            let supports = disks
                .iter()
                .all(|d| dot(sub(d.center, start), normal) + d.r <= eps);
            if !supports {
                continue;
            }
            let dir = sub(end, start);
            let mut turn = (dir[1].atan2(dir[0]) - heading).rem_euclid(TAU);
            if turn > TAU - ANGLE_EPS {
                turn = 0.0;
            }
            let length = len(dir);
            let edge = Edge {
                from: cur,
                to: j,
                normal,
                start,
                end,
            };
            let better = match &best {
                None => true,
                Some((bt, bl, _)) => {
                    turn < bt - ANGLE_EPS || ((turn - bt).abs() <= ANGLE_EPS && length > *bl)
                }
            };
            if better {
                best = Some((turn, length, edge));
            }
        }
        let Some((_, _, edge)) = best else {
            break;
        };
        if edges
            .first()
            .is_some_and(|e| e.from == edge.from && e.to == edge.to)
        {
            return Ok(path(&disks, &edges, eps));
        }
        let dir = sub(edge.end, edge.start);
        heading = dir[1].atan2(dir[0]);
        cur = edge.to;
        edges.push(edge);
    }
    Err(HullError::Open)
}

/// The closed path along `edges`, with an arc on each disk between two edges.
fn path(disks: &[Disk], edges: &[Edge], eps: f64) -> Hull {
    let start = edges[0].start;
    let mut segs = Vec::new();
    for (k, e) in edges.iter().enumerate() {
        let next = &edges[(k + 1) % edges.len()];
        segs.push(Segment::Line(e.end));
        let d = &disks[e.to];
        let a0 = e.normal[1].atan2(e.normal[0]);
        let sweep = (next.normal[1].atan2(next.normal[0]) - a0).rem_euclid(TAU);
        if d.r > eps && sweep > ANGLE_EPS && sweep < TAU - ANGLE_EPS {
            segs.push(Segment::Arc {
                through: on_circle(d, a0 + sweep / 2.0),
                to: next.start,
            });
        } else if len(sub(next.start, e.end)) > eps {
            segs.push(Segment::Line(next.start));
        }
    }
    // The path ends exactly where it starts.
    match segs.last_mut() {
        Some(Segment::Line(p))
        | Some(Segment::Arc { to: p, .. })
        | Some(Segment::Spline { to: p, .. }) => *p = start,
        None => {}
    }
    Hull::Path(start, segs)
}
