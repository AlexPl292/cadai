//! Convex hull of disks, points and circle arcs in plane coordinates: the outline made of
//! circle arcs and the lines tangent to them.
//!
//! The hull is walked by the direction of its outward normal, counter-clockwise. In each
//! direction the boundary is on the item that reaches farthest. An arc reaches farther than its
//! end points only in the directions of its own extent, so it is an item there and its end
//! points are items of their own.

use std::f64::consts::{PI, TAU};

use cad_kernel::Segment;

/// A disk in plane coordinates; a point is a disk of radius 0.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Disk {
    pub center: [f64; 2],
    pub r: f64,
}

/// An interval of directions (radians): its start and its length counter-clockwise.
type Range = (f64, f64);

/// One item of a hull.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Item {
    pub disk: Disk,
    /// The part of the circle that belongs to the item; `None`: the full disk.
    range: Option<Range>,
}

impl Item {
    pub(crate) fn disk(center: [f64; 2], r: f64) -> Item {
        Item {
            disk: Disk { center, r },
            range: None,
        }
    }

    pub(crate) fn point(p: [f64; 2]) -> Item {
        Item::disk(p, 0.0)
    }

    /// The arc of radius `r` about `center` from `from` to `to` that leaves `from` in the
    /// direction `tangent`. The caller adds both end points as items.
    pub(crate) fn arc(
        center: [f64; 2],
        r: f64,
        from: [f64; 2],
        tangent: [f64; 2],
        to: [f64; 2],
    ) -> Item {
        let (s, e) = (sub(from, center), sub(to, center));
        let (s, e) = if cross(s, tangent) > 0.0 {
            (s, e)
        } else {
            (e, s)
        };
        let a0 = angle_of(s);
        Item {
            disk: Disk { center, r },
            range: Some((a0, (angle_of(e) - a0).rem_euclid(TAU))),
        }
    }

    /// Whether the item counts in the directions right after `angle`.
    fn counts_after(&self, angle: f64) -> bool {
        self.range.is_none_or(|(a0, sweep)| {
            let d = (angle - a0).rem_euclid(TAU);
            d < sweep - ANGLE_EPS || d > TAU - ANGLE_EPS
        })
    }

    /// The angle from `angle` to the end of the item's range.
    fn remaining(&self, angle: f64) -> Option<f64> {
        self.range.map(|(a0, sweep)| {
            let d = (angle - a0).rem_euclid(TAU);
            if d <= sweep {
                sweep - d
            } else if d - sweep < TAU - d {
                // Rounding noise after the end.
                0.0
            } else {
                // Rounding noise before the start.
                sweep + TAU - d
            }
        })
    }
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

/// A piece of the outline up to this length is no edge (the kernel's point tolerance).
const MIN_EDGE: f64 = 1e-7;

fn sub(p: [f64; 2], q: [f64; 2]) -> [f64; 2] {
    [p[0] - q[0], p[1] - q[1]]
}

fn dot(p: [f64; 2], q: [f64; 2]) -> f64 {
    p[0] * q[0] + p[1] * q[1]
}

fn len(p: [f64; 2]) -> f64 {
    dot(p, p).sqrt()
}

fn angle_of(p: [f64; 2]) -> f64 {
    p[1].atan2(p[0])
}

fn on_circle(d: &Disk, angle: f64) -> [f64; 2] {
    at(d.center, d.r, [angle.cos(), angle.sin()])
}

/// One hull edge: the line from disk `from` to disk `to`, tangent to both, with the hull on
/// its left. It has no length where the two disks touch from inside.
#[derive(Debug, Clone, Copy)]
struct Edge {
    from: usize,
    to: usize,
    /// Outward unit normal (to the right of the travel direction).
    normal: [f64; 2],
    /// Direction of `normal`, continuous along the walk (it grows by 2π per turn).
    angle: f64,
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

/// How far `item` reaches in the direction `angle`, and the position of its contact point
/// there along the travel direction (90° counter-clockwise from `angle`).
fn reach(item: &Item, angle: f64) -> (f64, f64) {
    let (d, n) = (&item.disk, [angle.cos(), angle.sin()]);
    (dot(d.center, n) + d.r, cross(n, d.center))
}

/// The directions in which `b` reaches farther than `a` by more than `eps`, without regard to
/// the range of either.
fn overtakes(a: &Disk, b: &Disk, eps: f64) -> Option<Range> {
    let c = sub(b.center, a.center);
    let d = len(c);
    let more = b.r - a.r - eps;
    if more >= d {
        return Some((0.0, TAU));
    }
    if d <= eps || more <= -d {
        return None;
    }
    let half = (-more / d).acos();
    Some((angle_of(c) - half, 2.0 * half))
}

/// The first angle at or after `from` that starts a common part of both ranges longer than
/// `ANGLE_EPS`.
fn first_common(from: f64, p: Range, q: Range) -> Option<f64> {
    // The last start of a range at or before `from`, and the next one.
    let starts = |r: Range| {
        let s = from - (from - r.0).rem_euclid(TAU);
        [(s, s + r.1), (s + TAU, s + TAU + r.1)]
    };
    let mut first: Option<f64> = None;
    for (p0, p1) in starts(p) {
        for (q0, q1) in starts(q) {
            let s = from.max(p0).max(q0);
            if p1.min(q1) - s > ANGLE_EPS && first.is_none_or(|f| s < f) {
                first = Some(s);
            }
        }
    }
    first
}

/// The index of the item that is on the hull right after `angle`, of the items that `allowed`
/// takes: the one that reaches farthest; of equal ones the farthest along the travel
/// direction, then the one with the largest radius.
fn farthest(
    items: &[Item],
    angle: f64,
    eps: f64,
    allowed: impl Fn(usize) -> bool,
) -> Option<usize> {
    let all: Vec<(usize, f64, f64)> = (0..items.len())
        .filter(|&k| allowed(k) && items[k].counts_after(angle))
        .map(|k| {
            let (h, t) = reach(&items[k], angle);
            (k, h, t)
        })
        .collect();
    let h_max = all.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
    let level = || all.iter().filter(|c| c.1 >= h_max - eps);
    let t_max = level().map(|c| c.2).fold(f64::NEG_INFINITY, f64::max);
    level()
        .filter(|c| c.2 >= t_max - eps)
        .map(|c| c.0)
        // The first of equal radii.
        .reduce(|a, b| {
            if items[b].disk.r > items[a].disk.r {
                b
            } else {
                a
            }
        })
}

/// The hull edge from `from` to `to`, whose normal is near `angle`.
fn edge_between(items: &[Item], from: usize, to: usize, angle: f64, eps: f64) -> Edge {
    let (a, b) = (&items[from].disk, &items[to].disk);
    let c = sub(b.center, a.center);
    let d = len(c);
    let line = if d - (a.r - b.r).abs() > eps {
        tangent(a, b)
    } else {
        None
    };
    let (normal, start, end) = line.unwrap_or_else(|| {
        // One circle touches the other from inside, or both are the same circle.
        let n = if d <= eps {
            [angle.cos(), angle.sin()]
        } else if a.r > b.r {
            unit(c)
        } else {
            unit([-c[0], -c[1]])
        };
        (n, at(a.center, a.r, n), at(b.center, b.r, n))
    });
    let off = (angle_of(normal) - angle + PI).rem_euclid(TAU) - PI;
    Edge {
        from,
        to,
        normal,
        angle: angle + off,
        start,
        end,
    }
}

/// The edges of the hull of `items`, counter-clockwise for one turn.
fn walk(items: &[Item], eps: f64) -> Result<Vec<Edge>, HullError> {
    let mut angle = PI;
    let mut cur = farthest(items, angle, eps, |_| true).ok_or(HullError::Open)?;
    let mut edges: Vec<Edge> = Vec::new();
    // An item follows another at most once per turn, and one turn has fewer than 2n edges.
    for _ in 0..4 * items.len() + 8 {
        let end = items[cur].remaining(angle).map(|r| angle + r);
        let next = items
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != cur)
            .filter_map(|(_, item)| {
                let window = overtakes(&items[cur].disk, &item.disk, eps)?;
                first_common(angle, window, item.range.unwrap_or((0.0, TAU)))
            })
            .chain(end)
            .reduce(f64::min)
            .ok_or(HullError::Open)?;
        let to = farthest(items, next, eps, |k| k != cur).ok_or(HullError::Open)?;
        let edge = edge_between(items, cur, to, next, eps);
        if let Some(k) = edges
            .iter()
            .position(|e| e.from == cur && e.to == to && edge.angle - e.angle > PI)
        {
            return Ok(edges.split_off(k));
        }
        angle = angle.max(edge.angle);
        cur = to;
        edges.push(edge);
    }
    Err(HullError::Open)
}

/// Convex hull of `items` (at least one). Items inside a full disk add nothing. With `radius`,
/// every side between two neighbour items is a concave arc of that radius tangent to both;
/// it needs full disks and points only.
pub(crate) fn hull(items: &[Item], radius: Option<f64>) -> Result<Hull, HullError> {
    // A flat arc has its centre far away; its end points give its place.
    let scale = items
        .iter()
        .filter(|i| i.range.is_none_or(|(_, sweep)| sweep > 1.0))
        .map(|i| i.disk.center[0].abs().max(i.disk.center[1].abs()) + i.disk.r)
        .fold(1.0, f64::max);
    let r_max = items.iter().map(|i| i.disk.r).fold(0.0, f64::max);
    let eps = (1e-9 * scale).max(1e-14 * r_max);

    // The full disk `m` holds `k`.
    let holds = |m: &Item, k: &Item| {
        m.range.is_none() && len(sub(k.disk.center, m.disk.center)) + k.disk.r <= m.disk.r + eps
    };
    // Indices into `items` of the items that no full disk holds.
    let kept: Vec<usize> = (0..items.len())
        .filter(|&k| {
            let dk = &items[k];
            !items
                .iter()
                .enumerate()
                .any(|(m, dm)| m != k && holds(dm, dk) && (m < k || !holds(dk, dm)))
        })
        .collect();
    let kept_items: Vec<Item> = kept.iter().map(|&k| items[k]).collect();
    let disks: Vec<Disk> = kept_items.iter().map(|i| i.disk).collect();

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

    let edges = walk(&kept_items, eps)?;
    match radius {
        None => path(&disks, &edges, eps),
        Some(r) => {
            let all: Vec<Disk> = items.iter().map(|i| i.disk).collect();
            concave_path(&all, &kept, &edges, r, eps)
        }
    }
}

/// One piece of the outline of a hull.
#[derive(Debug, Clone, Copy)]
enum Piece {
    /// Line to the point.
    Line([f64; 2]),
    /// Counter-clockwise arc on the circle from the angle `a0` over `sweep`.
    Arc { on: Disk, a0: f64, sweep: f64 },
}

/// The closed path along `edges`, with an arc on each disk between two edges. Pieces too short
/// for an edge are left out; arcs of one circle that meet are one arc.
fn path(disks: &[Disk], edges: &[Edge], eps: f64) -> Result<Hull, HullError> {
    let short = eps.max(MIN_EDGE);
    let same = |a: &Disk, b: &Disk| {
        len(sub(a.center, b.center)) <= short && (a.r - b.r).abs() <= short && a.r > short
    };
    let mut start = edges[0].start;
    let mut last = start;
    let mut pieces: Vec<Piece> = Vec::new();
    for (k, e) in edges.iter().enumerate() {
        if len(sub(e.end, last)) > short {
            pieces.push(Piece::Line(e.end));
            last = e.end;
        }
        let next = edges
            .get(k + 1)
            .map_or(edges[0].angle + TAU, |next| next.angle);
        let (d, turn) = (disks[e.to], next - e.angle);
        if d.r * turn <= short {
            continue;
        }
        match pieces.last_mut() {
            Some(Piece::Arc { on, sweep, .. }) if same(on, &d) => *sweep += turn,
            _ => pieces.push(Piece::Arc {
                on: d,
                a0: e.angle,
                sweep: turn,
            }),
        }
        last = on_circle(&d, next);
    }
    // The first and the last piece can be parts of one arc too.
    if let [Piece::Arc { on, a0, sweep }, .., Piece::Arc {
        on: on_last,
        a0: a0_last,
        sweep: sweep_last,
    }] = pieces.as_mut_slice()
    {
        if same(on, on_last) {
            *a0 = *a0_last;
            *sweep += *sweep_last;
            start = on_circle(on, *a0);
            pieces.pop();
        }
    }
    match pieces.as_slice() {
        [Piece::Arc { on, .. }] => return Ok(Hull::Circle(*on)),
        [] | [_] => return Err(HullError::Open),
        _ => {}
    }
    let mut segs: Vec<Segment> = pieces
        .iter()
        .map(|p| match p {
            Piece::Line(to) => Segment::Line(*to),
            Piece::Arc { on, a0, sweep } => Segment::Arc {
                through: on_circle(on, a0 + sweep / 2.0),
                to: on_circle(on, a0 + sweep),
            },
        })
        .collect();
    // The path ends exactly where it starts.
    match segs.last_mut() {
        Some(Segment::Line(p))
        | Some(Segment::Arc { to: p, .. })
        | Some(Segment::Spline { to: p, .. }) => *p = start,
        None => {}
    }
    Ok(Hull::Path(start, segs))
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
