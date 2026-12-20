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
    /// No concave arc of the radius touches both items `a` and `b` (indices into the items) of
    /// a side; the radius must be above `min`.
    TooSmall { a: usize, b: usize, min: f64 },
    /// The concave arc of the side between items `a` and `b` cuts into item `item`.
    CutsInto { item: usize, a: usize, b: usize },
    /// Two concave arcs cross each other (the outline pinches).
    Cross,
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

/// Convex hull of `items` (at least one). Disks inside another disk add nothing. With
/// `radius`, every side between two neighbour items is a concave arc of that radius tangent
/// to both.
pub(crate) fn hull(items: &[Disk], radius: Option<f64>) -> Result<Hull, HullError> {
    let scale = items
        .iter()
        .map(|d| d.center[0].abs().max(d.center[1].abs()) + d.r)
        .fold(1.0, f64::max);
    let eps = 1e-9 * scale;

    // `m` holds `k`.
    let holds = |m: &Disk, k: &Disk| len(sub(k.center, m.center)) + k.r <= m.r + eps;
    // Indices into `items` of the disks that no other disk holds.
    let kept: Vec<usize> = (0..items.len())
        .filter(|&k| {
            let dk = &items[k];
            !items
                .iter()
                .enumerate()
                .any(|(m, dm)| m != k && holds(dm, dk) && (m < k || !holds(dk, dm)))
        })
        .collect();
    let disks: Vec<Disk> = kept.iter().map(|&k| items[k]).collect();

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
            return match radius {
                None => Ok(path(&disks, &edges, eps)),
                Some(r) => concave_path(items, &kept, &edges, r, eps),
            };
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

fn unit(p: [f64; 2]) -> [f64; 2] {
    let l = len(p);
    [p[0] / l, p[1] / l]
}

fn cross(p: [f64; 2], q: [f64; 2]) -> f64 {
    p[0] * q[1] - p[1] * q[0]
}

fn at(c: [f64; 2], r: f64, dir: [f64; 2]) -> [f64; 2] {
    [c[0] + r * dir[0], c[1] + r * dir[1]]
}

/// A concave hull side: the minor arc about `center` from `start` to `end`.
#[derive(Debug, Clone, Copy)]
struct Side {
    center: [f64; 2],
    start: [f64; 2],
    end: [f64; 2],
}

impl Side {
    /// Whether `q` (on the arc's circle) is on the arc, clear of both ends by more than `eps`.
    fn holds_inside(&self, q: [f64; 2], eps: f64) -> bool {
        if len(sub(q, self.start)) <= eps || len(sub(q, self.end)) <= eps {
            return false;
        }
        let (s, e, v) = (
            sub(self.start, self.center),
            sub(self.end, self.center),
            sub(q, self.center),
        );
        let turn = cross(s, e).signum();
        cross(s, v) * turn > 0.0
            && cross(v, e) * turn > 0.0
            && dot(v, [s[0] + e[0], s[1] + e[1]]) > 0.0
    }
}

/// Whether the concave arcs `s` and `t` (both of radius `r`) cross.
fn sides_cross(s: &Side, t: &Side, r: f64, eps: f64) -> bool {
    let dc = sub(t.center, s.center);
    let d = len(dc);
    if d <= eps || d > 2.0 * r + eps {
        return false;
    }
    let h = (r * r - d * d / 4.0).max(0.0).sqrt();
    let mid = [s.center[0] + dc[0] / 2.0, s.center[1] + dc[1] / 2.0];
    let perp = [-dc[1] / d, dc[0] / d];
    [h, -h].into_iter().any(|k| {
        let q = at(mid, k, perp);
        s.holds_inside(q, eps) && t.holds_inside(q, eps)
    })
}

/// The closed path along `edges` with a concave arc of radius `r` for each side, tangent to
/// both its items, and an arc on each disk between two sides. `kept` maps disk indices of
/// `edges` to indices into `items`.
fn concave_path(
    items: &[Disk],
    kept: &[usize],
    edges: &[Edge],
    r: f64,
    eps: f64,
) -> Result<Hull, HullError> {
    // A cut into an item is measured against the part size: a shallow cut matters at any
    // radius. Arc ends and crossings use a tolerance that grows with the radius.
    let cut_eps = eps;
    let eps = eps.max(1e-9 * r);
    let mut sides = Vec::with_capacity(edges.len());
    for e in edges {
        let (ia, ib) = (kept[e.from], kept[e.to]);
        let (a, b) = (&items[ia], &items[ib]);
        let ab = sub(b.center, a.center);
        let d = len(ab);
        let (ra, rb) = (r + a.r, r + b.r);
        let p = (d * d + ra * ra - rb * rb) / (2.0 * d);
        let h2 = ra * ra - p * p;
        if d >= ra + rb - eps || h2 <= 0.0 {
            return Err(HullError::TooSmall {
                a: ia,
                b: ib,
                min: (d - a.r - b.r) / 2.0,
            });
        }
        // The arc centre is on the outer side (right of the travel direction).
        let (u, h) = ([ab[0] / d, ab[1] / d], h2.sqrt());
        let center = [
            a.center[0] + p * u[0] + h * u[1],
            a.center[1] + p * u[1] - h * u[0],
        ];
        if let Some(item) =
            (0..items.len()).find(|&k| len(sub(items[k].center, center)) < r + items[k].r - cut_eps)
        {
            return Err(HullError::CutsInto { item, a: ia, b: ib });
        }
        sides.push(Side {
            center,
            start: at(center, r, unit(sub(a.center, center))),
            end: at(center, r, unit(sub(b.center, center))),
        });
    }
    for i in 0..sides.len() {
        for j in i + 1..sides.len() {
            if sides_cross(&sides[i], &sides[j], r, eps) {
                return Err(HullError::Cross);
            }
        }
    }

    let n = edges.len();
    let start = sides[0].start;
    let mut segs = Vec::new();
    for k in 0..n {
        let (e, s) = (&edges[k], &sides[k]);
        let mid = unit([
            s.start[0] + s.end[0] - 2.0 * s.center[0],
            s.start[1] + s.end[1] - 2.0 * s.center[1],
        ]);
        segs.push(Segment::Arc {
            through: at(s.center, r, mid),
            to: s.end,
        });
        // The arc on the disk at the end of side k, to the start of side k + 1. It sweeps the
        // turn of the tangent-line hull there, plus the angles by which both concave contacts
        // lie beyond the tangent points.
        let (next_e, next_s) = (&edges[(k + 1) % n], &sides[(k + 1) % n]);
        let disk = &items[kept[e.to]];
        if disk.r <= eps {
            continue;
        }
        let a0 = e.normal[1].atan2(e.normal[0]);
        let mut sweep = (next_e.normal[1].atan2(next_e.normal[0]) - a0).rem_euclid(TAU);
        if sweep > TAU - ANGLE_EPS {
            sweep = 0.0;
        }
        let v_in = unit(sub(s.center, disk.center));
        let v_out = unit(sub(next_s.center, disk.center));
        let extra_in = cross(v_in, e.normal).atan2(dot(v_in, e.normal));
        let extra_out = cross(next_e.normal, v_out).atan2(dot(next_e.normal, v_out));
        let sweep = sweep + extra_in + extra_out;
        if sweep >= TAU - ANGLE_EPS {
            return Err(HullError::Cross);
        }
        if sweep > ANGLE_EPS {
            let a_in = v_in[1].atan2(v_in[0]);
            segs.push(Segment::Arc {
                through: on_circle(disk, a_in + sweep / 2.0),
                to: next_s.start,
            });
        }
    }
    // The path ends exactly where it starts.
    if let Some(Segment::Arc { to: p, .. }) = segs.last_mut() {
        *p = start;
    }
    Ok(Hull::Path(start, segs))
}
